<div align="center">

<img src="assets/pihatu.svg" width="112" alt="Pihatu's icon, a feather">

# Pihatu · පිහාටු

**Type Sinhala the way it sounds, in any Windows app.**<br>
`oyaata kohomadha` → **ඔයාට කොහොමද**

[![License: MIT](https://img.shields.io/badge/license-MIT-2ea043)](LICENSE)
[![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4)](#installing)
[![Network: none](https://img.shields.io/badge/network-none-2ea043)](#privacy-and-security)
[![Telemetry: none](https://img.shields.io/badge/telemetry-none-2ea043)](#privacy-and-security)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-99184a)](CONTRIBUTING.md)

[![Rust](https://img.shields.io/badge/Rust-1.88%2B-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Text Services Framework](https://img.shields.io/badge/Windows-Text%20Services%20Framework-0078d4)](https://learn.microsoft.com/windows/win32/tsf/text-services-framework)
[![GPUI](https://img.shields.io/badge/GPUI-0.3-18181b?logo=zedindustries&logoColor=white)](https://gpui.rs)
[![WiX Toolset](https://img.shields.io/badge/WiX%205-MSI-512bd4?logo=dotnet&logoColor=white)](https://wixtoolset.org)
[![HTML](https://img.shields.io/badge/HTML-no%20scripts-e34f26?logo=html5&logoColor=white)](assets/guide.html)
[![Unicode](https://img.shields.io/badge/Unicode-U%2B0D80%E2%80%930DFF-5b21b6?logo=unicode&logoColor=white)](https://www.unicode.org/charts/PDF/U0D80.pdf)

[**Website and download**](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/) ·
[**Typing guide**](assets/guide.html) ·
[**Report a problem**](../../issues/new) ·
[**Contribute**](CONTRIBUTING.md) ·
[**Changelog**](CHANGELOG.md) ·
[**Terms**](TERMS.md) ·
[**Privacy**](PRIVACY.md)

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/studio-practice.png">
  <img src="assets/screenshots/studio-practice-light.png" width="860" alt="Pihatu Studio, with Sinhala appearing as Latin letters are typed">
</picture>

</div>

*Pihatu* means feather. The part that sits in your applications weighs 360 KB, adds about 50 KB of memory to
each, and never goes online.

- **By ear.** `t` is ට and `th` is ත, `d` is ඩ and `dh` is ද. This is the scheme known as Singlish.
- **Real Sinhala.** Rakaransaya, yansaya, repaya, touching and prenasalised letters come out as proper Unicode.
- **Private.** Nothing you type is stored or sent, and password fields are left alone.
- **Two sizes.** The keyboard with a window to practise in, 5.3 MB, or [Pihatu Mini](#which-one), only the keyboard,
  1.1 MB.

## Table of contents

- [Installing](#installing)
  - [Which one?](#which-one)
  - [Updating and removing](#updating-and-removing)
  - [If something is off](#if-something-is-off)
- [Typing](#typing)
  - [All letters](#all-letters)
  - [Joining letters](#joining-letters)
- [What is in the box](#what-is-in-the-box)
- [Architecture](#architecture)
  - [The parts](#the-parts)
  - [From key to letter](#from-key-to-letter)
  - [What runs, and when](#what-runs-and-when)
  - [Studio and its sandbox](#studio-and-its-sandbox)
- [Why it is light](#why-it-is-light)
  - [What the bundle is made of](#what-the-bundle-is-made-of)
- [Privacy and security](#privacy-and-security)
- [When something goes wrong](#when-something-goes-wrong)
- [Building](#building)
  - [Linux](#linux)
- [Website](#website)
- [Tests](#tests)
- [Project status](#project-status)
- [Contributing](#contributing)
- [Terms, privacy and licence](#terms-privacy-and-licence)
- [Acknowledgements](#acknowledgements)

## Installing

You need Windows 10 or 11 on an ordinary (x64) computer.

1. Download Pihatu from the [website](https://im-ushan-ikshana.github.io/pihatu-light-as-feather/#download), which
   always has the latest version, and open it. Choose
   **Next**, then **Install**. Windows asks for your permission, because a keyboard works in every application.
2. Leave the box on the last page ticked and choose **Finish**. That puts Pihatu under
   <kbd>Win</kbd> + <kbd>Space</kbd>, Studio on your desktop, and the feather next to the clock.
3. Press <kbd>Win</kbd> + <kbd>Space</kbd>, choose Pihatu, and type.

> [!NOTE]
> The installer is not signed with a certificate, so Windows may warn of an unknown publisher. Applications
> that were open before may have to be restarted to notice the new keyboard.

### Which one?

| | **Pihatu** | **Pihatu Mini** |
| --- | --- | --- |
| File | `Pihatu-0.1.3-x64.msi` | `Pihatu-Mini-0.1.3-x64.msi` |
| Download, and on the disk | 5.3 MB, 15.8 MB | **1.1 MB**, 1.2 MB |
| The keyboard, for 64-bit and 32-bit applications | ✓ | ✓ |
| The feather next to the clock, with settings and the typing guide | ✓ | ✓ |
| Studio, to practise, look up letters and read the terms | ✓ | |

They type exactly the same. Installing one replaces the other and keeps your settings.

### Updating and removing

| | |
| --- | --- |
| **Update** | Open the newer `.msi`. It replaces the old version and keeps your settings |
| **Remove** | *Settings → Apps → Installed apps → Pihatu*. That also removes your settings, the shortcut and everything else Pihatu has stored in your account. Windows may ask for a restart, since the keyboard is loaded in the applications you have typed in |
| **Install unattended** | `msiexec /i Pihatu-0.1.3-x64.msi /qn` as administrator |
| **Others on the same computer** | They find the keyboard installed, and switch it on for themselves in Studio's settings. *Pihatu* in the Start menu brings up the feather, and its menu opens Studio. In Pihatu Mini, the menu itself has *Switch on or repair the keyboard* |

### If something is off

> [!TIP]
> Pihatu shows up twice under <kbd>Win</kbd> + <kbd>Space</kbd>, or the full stop types a letter? Open Studio,
> go to **Settings**, and choose **Repair**. In Pihatu Mini, click the feather and choose **Switch on or repair the
> keyboard**.

If Pihatu does not show up at all, open *Settings → Time & language → Language & region*, add Sinhala, and
choose Pihatu among its keyboards. If a letter is not what you would expect,
[tell us](../../issues/new) what you typed, what you got, and what you wanted.

## Typing

Letters are typed the way they sound. A plain `t` or `d` is the hard ට ඩ, and an `h` makes it the soft ත ද.

| You type | You get | | You type | You get |
| --- | --- | --- | --- | --- |
| `mata` | මට | | `kohomadha` | කොහොමද |
| `katha` | කත | | `shrii laxkaa` | ශ්‍රී ලංකා |
| `ammaa` | අම්මා | | `gnaanaya` | ඥානය |

Capitals matter: Shift picks the other letter, as in `n` න and `N` ණ, or `l` ල and `L` ළ. Caps Lock is ignored.
The [typing guide](assets/guide.html) has everything on one page, and opens from the feather and from Studio.

### All letters

| | |
| --- | --- |
| Vowels | `a` අ · `aa` ආ · `A` `ae` ඇ · `AA` `Aa` `aee` ඈ · `i` ඉ · `ii` `ee` `I` ඊ · `u` උ · `uu` `oo` `U` ඌ · `e` එ · `E` `ea` ඒ · `ai` ඓ · `o` ඔ · `O` `oe` ඕ · `au` ඖ · `R` `Ru` ඍ · `RR` `Ruu` ඎ |
| Hard | `t` ට · `T` ඨ · `d` ඩ · `D` ඪ · `N` ණ |
| Soft, with an h | `th` ත · `Th` `TH` ථ · `dh` ද · `Dh` `DH` ධ · `n` න |
| Velar | `k` ක · `kh` ඛ · `g` ග · `gh` ඝ · `X` ඞ |
| Palatal | `c` `ch` `C` ච · `Ch` `chh` ඡ · `j` ජ · `jh` ඣ · `kn` ඤ · `gn` ඥ |
| Labial | `p` ප · `ph` ඵ · `b` බ · `bh` භ · `m` ම · `f` ෆ |
| Others | `y` ය · `r` ර · `l` ල · `L` ළ · `v` `w` ව · `sh` ශ · `S` `Sh` `SH` ෂ · `s` ස · `h` හ |
| Prenasalised | `ng` `ndg` ඟ · `nj` ඦ · `nd` `Nd` ඬ · `ndh` ඳ · `mb` `B` ඹ |
| Signs | `x` ං · `H` ඃ · `Q` ෴ |

<details>
<summary>The key map in Studio</summary>
<br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/studio-key-map.png">
  <img src="assets/screenshots/studio-key-map-light.png" width="860" alt="The key map in Studio, with every letter and its keys">
</picture>
</details>

### Joining letters

| | | |
| --- | --- | --- |
| Rakaransaya | `r` after a consonant goes underneath | `kra` ක්‍ර |
| Yansaya | `y` after a consonant attaches to it | `kya` ක්‍ය |
| Repaya | `r` before a consonant goes on top. The modern spelling කර්ම is a setting | `karma` කර්‍ම |
| Touching letters | Some pairs are written as one | `ksha` ක්‍ෂ · `thva` ත්‍ව · `dhva` ද්‍ව |
| Prenasalised letters | Merge by themselves, unless another consonant follows | `kandha` කඳ · `chandhra` චන්ද්‍ර · `ingreesi` ඉංග්‍රීසි |
| Keeping letters apart | `q` in between stops them from merging | `kanqdha` කන්ද · `agqni` අග්නි |

## What is in the box

| | What it does | Do you need it? |
| --- | --- | --- |
| **The keyboard**<br>`pihatu.dll` | Turns what you type into Sinhala, inside the application you type in | Yes. This is Pihatu |
| **The feather**<br>`pihatu-tray.exe` | An icon next to the clock, with a small menu | No. Handy, and off at sign-in until you ask for it |
| **Studio**<br>`pihatu-studio.exe` | A window to practise in, look up letters and change settings | No. Opens only when you open it |
| **The typing guide**<br>`assets/guide.html` | Every letter and its keys on one page, for screens of any size and for paper | Built into the feather and Studio. Works on its own, too |

The keyboard comes in a 64-bit and a 32-bit edition, so that it works in old applications as well.

## Architecture

Everything that knows Sinhala is in one crate, `pihatu-core`. Everything around it only carries keys in and text
out, so the keyboard, Studio and the typing guide cannot disagree.

```mermaid
flowchart LR
    user(["You"])
    subgraph app["Any application"]
        dll["<b>pihatu.dll</b><br/>the keyboard"]
    end
    windows["<b>Windows</b><br/>Text Services Framework"]
    tray["<b>pihatu-tray.exe</b><br/>the feather"]
    studio["<b>pihatu-studio.exe</b><br/>Studio, sandboxed"]
    registry[("Your settings<br/>in the registry")]
    guide["<b>Typing guide</b><br/>in your browser"]

    user -->|keys| windows
    windows <-->|"keys in, Sinhala out"| dll
    user -->|menu| tray
    tray -->|opens| studio
    tray -->|opens| guide
    studio -->|opens| guide
    tray --> registry
    studio --> registry
    registry -.->|"read when a text field<br/>gets the focus"| dll
```

### The parts

```mermaid
flowchart TB
    subgraph portable["Any platform"]
        core["<b>pihatu-core</b><br/>the engine<br/><i>no_std, no unsafe, no allocations</i>"]
        ffi["<b>pihatu-ffi</b><br/>C interface"]
    end
    subgraph win["Windows"]
        settings["<b>pihatu-settings</b><br/>keyboard list, startup, shortcut, guide"]
        pwin["<b>pihatu-win</b><br/>keyboard and feather"]
        subgraph own["Own workspace, own lockfile"]
            pstudio["<b>pihatu-studio</b>"]
            gpui["GPUI<br/><i>some 250 crates</i>"]
        end
        msi["<b>installer</b><br/>one MSI"]
    end
    adapters["<b>pihatu-linux</b><br/>IBus engine, Fcitx5 addon<br/><i>not released yet</i>"]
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

| Crate | Contents | Third-party crates |
| --- | --- | ---: |
| [`pihatu-core`](pihatu-core) | Keyboard scheme, composition, pre-edit state | 1 |
| [`pihatu-ffi`](pihatu-ffi) | Panic-safe `extern "C"` functions and a generated header | 1 |
| [`pihatu-win`](pihatu-win) | The keyboard and the feather, with `pihatu-settings` | 19 |
| [`pihatu-settings`](pihatu-settings) | What concerns the user's account, shared by all three Windows programs | |
| [`pihatu-studio`](pihatu-studio) | Studio. Outside the workspace, so that nothing it needs can find its way into the keyboard | 259 |
| [`pihatu-linux`](pihatu-linux) | IBus engine and Fcitx5 addon | |

<details>
<summary><b>Where to find what</b></summary>

```text
assets/
  pihatu.svg, pihatu-small.svg   the icon; the simpler one is for sizes below 32 pixels
  pihatu.ico                     both, at 16 to 256 pixels
  guide.template.html            the typing guide, with gaps
  guide.html                     the gaps filled in by a test, from what the engine does
pihatu-core/src/
  keymap.rs                      which keys mean what: one table, RULES
  compose.rs                     how letters combine into well-formed Unicode
  engine.rs                      the state machine frontends talk to
  scheme.rs                      the keymap as something to show to people
  secret.rs                      a buffer that erases what it lets go of
pihatu-ffi/                      src/lib.rs, include/pihatu.h (generated), cbindgen.toml
pihatu-linux/                    ibus/engine.c, fcitx5/engine.cpp and what they are installed with
pihatu-win/src/
  service.rs                     the text service: keys in, composition out
  keyboard.rs                    reading a key press
  protection.rs                  password fields and other places to stay out of
  edit_session.rs                running code under a document lock
  registration.rs                what regsvr32 triggers
  bin/pihatu-tray/               the feather
pihatu-settings/src/
  account.rs                     setting up and cleaning up an account, for the installer
  keyboard.rs                    the list under Win+Space
  keys.rs                        what is printed on the user's keys
  legal.rs                       reads the legal texts, for Studio and the website
installer/
  build.ps1                      builds everything and packs it into two MSIs, with and without Studio
  Package.wxs                    what is installed where, and in which order
  Dialogs.wxs, Texts.wxl         what one gets to see
  notices.ps1                    collects the licences of all third-party code
tools/
  site.ps1                       puts the engine and the installer into the website
  feather/                       draws the feather and the keyboard
web/                             the website, ready to be served
pihatu-studio/src/
  helper.rs                      the part outside of the sandbox
  sandbox.rs                     the sandbox, and a test that tries to break out
  protocol.rs                    what passes between the two
  practice.rs                    the practice box, minus the box
  ui/                            layout, shell, pages, parts, motion, theme
```

</details>

### From key to letter

```mermaid
sequenceDiagram
    actor You
    participant App as Your application
    participant TSF as Windows (TSF)
    participant P as pihatu.dll
    participant E as Engine
    You->>App: press K
    App->>TSF: key K
    TSF->>P: do you want this one?
    P->>P: password field? shortcut?
    P-->>TSF: yes
    TSF->>P: here it is
    P->>E: k
    E->>E: compose all keys of the word again
    E-->>P: ක්
    P->>App: replace the underlined word
    App-->>You: ක්
```

The engine keeps the **keys** of the word being typed, at most 32, and works out the text from all of them after
every key. Nothing is patched. That is what makes it simple and hard to break:

| You type | Keys kept | You see | |
| --- | --- | --- | --- |
| <kbd>k</kbd> | `k` | ක් | A bare consonant has an al-lakuna |
| <kbd>r</kbd> | `kr` | ක්‍ර් | Together they are a conjunct, joined by an invisible ZWJ |
| <kbd>i</kbd> <kbd>i</kbd> | `krii` | ක්‍රී | The vowel replaces the last al-lakuna |
| <kbd>Backspace</kbd> | `kri` | ක්‍රි | Drop a key, compose again. No special cases |
| <kbd>Space</kbd> | | ක්‍රි | The word is final, the buffer is erased, and the application gets the space |

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Idle
    Idle --> Composing: a letter
    Composing --> Composing: a letter, or Backspace
    Composing --> Idle: Backspace on the last key
    Composing --> Finished: Space, Enter, punctuation,<br/>arrows, a click, another window
    Finished --> Idle: text stays, buffer is erased
    note right of Composing: The word is underlined in the document
```

1. **Keys to tokens.** A trie finds the longest sequence that means something: `aa` before `a`.
2. **Tokens to text.** Vowels become signs after a consonant, `r` and `y` attach, `ndh` becomes ඳ unless another
   consonant follows. The result is in the order Unicode wants, even where it is drawn the other way round.
3. **Text to document.** The word is a *composition*: the application shows it underlined, in place. There are no
   simulated backspaces, so nothing can get out of step.

A word with more than 32 keys commits all but its last syllable, which might still change. A key that is held down
can never fill up memory.

<details>
<summary><b>What happens to digits and punctuation</b></summary>
<br>

They end the word, and are typed by the ordinary layout Windows keeps beneath every input method. That should be US
English. Depending on what else is or was on the account, it can be Windows' own Sinhala layout instead, where the
key for a full stop is a ග. So Pihatu compares what would come out with what is printed on the key, and types the
latter itself if they differ.

</details>

### What runs, and when

| When | What happens |
| --- | --- |
| You install | The files go to `C:\Program Files\Pihatu`, and the keyboard is registered. If anything fails, all of it is undone |
| You sign in | Nothing. Only if you have asked for it, the feather appears |
| You switch to Pihatu | Windows loads `pihatu.dll` into the application you are in |
| You type | The DLL answers within that application. No other process is involved |
| You go to another application | The word you were typing is finished and erased. The DLL is loaded there, too |
| You click the feather | A menu: Studio, typing guide, repaya, startup |
| You open Studio | Two processes start, see below. Opening it again brings the window to the front |
| You close Studio | Both end, and the sandbox is deleted. Nothing stays in the background |

A setting is a value in the registry, under `HKEY_CURRENT_USER\Software\Pihatu`, which the keyboard reads the next
time a text field gets the focus.

### Studio and its sandbox

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/studio-status.png">
  <img src="assets/screenshots/studio-status-light.png" width="860" alt="Studio's status, let down from the title bar like a curtain: network blocked, running in a sandbox, keyboard installed">
</picture>

GPUI is a fine toolkit and a lot of other people's code. So Studio trusts it with drawing, and with nothing else:

```mermaid
flowchart LR
    you(["You"]) -->|open| helper
    subgraph outside["Your account"]
        helper["<b>Helper</b><br/>no window, 1 thread"]
        reg[("Settings, startup,<br/>shortcut, guide")]
    end
    subgraph sandbox["AppContainer without capabilities"]
        window["<b>Window</b><br/>GPUI and all the rest"]
    end
    net(["Network"])
    files(["Files, registry,<br/>other programs"])
    helper -->|starts, and watches| window
    window -->|"1 byte: one of 9 requests"| helper
    helper -->|"how things stand, or an error"| window
    helper --> reg
    window -. blocked .-x net
    window -. blocked .-x files
```

- The **window** runs in an AppContainer, the mechanism behind Store apps and browser tabs. It is given no
  capabilities, and so has no network. The kernel enforces that, whatever the code in there tries. A job object
  keeps it from starting programs and ends it together with the helper.
- The **helper** is the same file, started by you. It sets up the sandbox and then waits. A request is a single byte
  out of a list of nine, so there is nothing to inject and no parser to attack. Anything else ends the conversation.
- Every answer carries **how things stand now**, not what was asked for. A tick appears once a setting has been
  saved.

> [!IMPORTANT]
> No sandbox, no Studio. If it cannot be set up, Studio says why and does not start.

The interface adapts to its window from 480 pixels up, follows the light or dark mode of Windows, and keeps still if
animation effects are turned off in Windows. Everything can be reached with <kbd>Tab</kbd>, and screen readers are
told what it is.

## Why it is light

The installer is 5.3 MB and puts 15.8 MB on the disk. Nine tenths of that is Studio, and Studio is not running. What
counts while you work is this:[^measured]

| | On disk | Memory of its own | Threads | Processor when idle | Runs |
| --- | ---: | ---: | ---: | ---: | --- |
| **Keyboard**, per application | 0.36 MB | **0.05 MB** | **0** | none | while you type in that application |
| **Feather** | 0.46 MB | 3.6 MB | 1 | none | if you want it |
| **Studio**, window | 14.1 MB | 75 MB | 26 | about 1 % of one core | while it is open |
| **Studio**, helper | *(same file)* | 4.5 MB | 1 | none | while it is open |

- **The keyboard is not a program.** There is no process, no service and nothing to start. Windows calls it when a
  key arrives, and it returns.
- **45 ns per key** for typical words, 0.7 µs with the buffer at its fullest. A screen at 120 Hz draws a new picture
  every 8,300 µs.
- **No allocations in the engine.** All it knows about a word fits in 640 bytes of fixed size.
- **No tables to load.** The scheme is turned into a trie by the compiler and is part of the code.
- **No file and no registry access while typing.** Settings are read when a text field gets the focus.
- **No C++ runtime to install.** It is linked in, as is everything but Windows itself.

### What the bundle is made of

Windows does not load programs, it maps them: an `.exe` or `.dll` is read page by page, when a page is first used.
Code that never runs is never read, costs no memory, and slows nothing down. And most of Studio is its toolkit,
[GPUI](https://gpui.rs), which draws straight on the graphics card:

```mermaid
pie showData
    title What Studio's 14 MB are, in MB
    "GPUI: windows, layout, Direct3D" : 2.9
    "Photo formats it never opens" : 2.9
    "Tables and constants" : 1.8
    "Drawing the icons (SVG)" : 1.2
    "Shaping Sinhala text" : 1.1
    "Regular expressions" : 0.9
    "Screen reader support" : 0.3
    "Studio itself" : 0.5
    "Everything else" : 1.9
```

The decoders for JPEG, WebP, EXR, TIFF and so on are part of GPUI and not optional. A web view would have made the
file smaller and Studio heavier: it starts a browser, with several processes, and a browser is made for going online.
One file that needs nothing installed, starts in about 0.2 s (0.6 s the first time) and can be cut off from the
network was worth 14 MB.

**The keyboard has none of this.** Of the 19 crates it is built from, 14 are Microsoft's bindings for Windows, 4 only
do their work inside the compiler, and 1 erases memory. That last one is all the engine uses.

[^measured]: Release builds on one Windows 11 computer, December 2026. "Memory of its own" is private memory; code is
    shared between applications and not counted. For the keyboard it is what loading the DLL and creating its text
    service adds to a process, which takes about 0.6 ms.

## Privacy and security

- **No network.** No update checks, no telemetry, no crash reports, no account. Networking crates are not allowed
  into the keyboard, and a test sees to it. Studio is cut off by Windows. For new versions or help, visit this page
  yourself.
- **Nothing you type is written down.** No logs, no history, no learning. Only settings are stored.
- **Buffers are erased** on every commit, reset, focus change and exit. This covers Pihatu's own memory. Text handed
  to an application or to Windows is copied by them, and those copies are out of its reach.
- **Password fields are off limits.** Pihatu steps aside for password and PIN fields, for fields that disable input
  methods, and on the secure desktop (UAC, sign-in).
- **No administrator rights** to run any of it. Windows asks for them to install, update and remove it.
- **`unsafe` is kept to the edges:** COM, Win32 and the C interface, each use with its reason next to it. The engine
  contains none.
- **The typing guide** is a file on your computer without scripts, and tells the browser to load nothing.

> [!WARNING]
> An application that does not mark its password field cannot be recognised. When in doubt, switch to English with
> <kbd>Win</kbd> + <kbd>Space</kbd> before typing a password.

Found a hole? Please do not open an issue. [SECURITY.md](SECURITY.md) says how to report it.

## When something goes wrong

| | What Pihatu does |
| --- | --- |
| A bug in the keyboard | Caught before it reaches the application. The key arrives as if Pihatu were not there |
| An application refuses a change to its text | The word so far stays, and the key goes to the application |
| A document closes in the middle of a word | Pihatu lets go of it |
| A setting cannot be saved | Says what failed and what Windows says about it, and offers to try again. The control keeps showing what is the case |
| A file is missing | Names it, and the folder it belongs in |
| Studio's window crashes | The helper notices and tells you. The keyboard is not affected |
| Studio is opened while it is closing | The new one waits its turn instead of giving up |

## Building

You need [Rust](https://rustup.rs), the Visual Studio build tools with a Windows SDK, and the
[.NET SDK](https://dotnet.microsoft.com/download) 6 or later. No administrator rights.

```powershell
powershell -ExecutionPolicy Bypass -File installer\build.ps1
```

```mermaid
flowchart LR
    src["Sources"] --> x64["Keyboard and feather<br/>64-bit"]
    src --> x86["Keyboard<br/>32-bit"]
    src --> st["Studio"]
    ver{{"A version tagged<br/>on master"}} -.->|"GitHub Actions"| src
    lock["Both lockfiles"] --> notices["Licences of all<br/>third-party code"]
    x64 & x86 & st & notices --> wix["WiX<br/><i>from NuGet, by itself</i>"]
    wix --> ice{"Windows' own<br/>checks pass?"}
    ice -->|yes| msi["dist: Pihatu, Pihatu Mini<br/>and SHA256SUMS.txt"]
    ice -->|no| stop["Build fails"]
```

The first time takes ten minutes or so. The results are in `dist`: both installers, and `SHA256SUMS.txt`.

> [!NOTE]
> GitHub does the same, in [`build.yml`](.github/workflows/build.yml), when a version is tagged **and** the tag is on
> `master`. It keeps the installers and their checksums as artifacts, drafts a release, and then puts the
> [website](.github/workflows/website.yml) online that offers these very installers.

Single programs, while working on them:

```powershell
cargo build --release -p pihatu-win                  # keyboard and feather
cd pihatu-studio; cargo build --release; cd ..       # Studio
```

The programs find each other if they are in the same folder. To try the keyboard without the installer, register it
from an administrator prompt with `regsvr32 pihatu.dll`, and remove it with `regsvr32 /u pihatu.dll`.

> [!TIP]
> To have Studio show where updates and help are to be found, set `repository` in `pihatu-studio/Cargo.toml` before
> building.

### Linux

Releases are for Windows only at present. The sources for Linux are here and share the engine, but have not been run
yet.

<details>
<summary><b>IBus</b></summary>
<br>

Needs the libibus development files (`libibus-1.0-dev` on Debian).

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

Needs CMake and the Fcitx5 development files (`libfcitx5core-dev` on Debian).

```sh
cargo build --release -p pihatu-ffi
cmake -S pihatu-linux/fcitx5 -B build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr
cmake --build build && sudo cmake --install build
fcitx5 -rd
```

</details>

## Website

The folder [`web`](web) is Pihatu's website, complete and ready to be put on any server. There is nothing to build:
open `web/index.html` and it is there. The keyboard can be tried on its front page, with the same engine, compiled to
32 KB of WebAssembly.

- **It keeps the promises the app makes.** No cookies, no analytics, nothing from other servers, not even a font. A
  content security policy makes the browser hold it to that.
- **One feather, all the way down.** It drifts behind the picture of Studio, and what comes out below is the same
  feather in other pictures, taken as it lands on the keyboard, shadow included. The cut is where nobody can see it.
- **It falls gracefully.** The pictures of the fall load after everything else, and not at all if someone has turned
  off animations or is saving data. The page is complete without them, and without scripts.
- **It can be found.** Titles, descriptions, `robots.txt`, `sitemap.xml`, `llms.txt`, the data for search engines and
  the picture for messengers are all written from what is on the pages, so they cannot say anything else.
- **The pictures are Pihatu's own.** [`tools/feather`](tools/feather) draws the feather from a million strands and
  follows the light through them.

It is at <https://im-ushan-ikshana.github.io/pihatu-light-as-feather/>, and every tagged version goes there by itself.
Should it move, the build learns that from GitHub Pages. The copy in this folder is told like this:

```powershell
tools\site.ps1 -Address https://pihatu.example
```

> [!TIP]
> Afterwards, sign the website up in [Google Search Console](https://search.google.com/search-console) and
> [Bing Webmaster Tools](https://www.bing.com/webmasters), and hand in the address of `sitemap.xml`. That is what gets
> a new website into the index.

`tools\site.ps1` also brings the engine and the download up to date, and is part of building the installer.
[CONTRIBUTING.md](CONTRIBUTING.md#changing-the-website-or-a-legal-text) has the rest.

## Tests

```sh
cargo test --workspace                 # everything but Studio, on any platform
cd pihatu-studio && cargo test         # Studio, on Windows
```

They leave the computer as they found it. Among other things they

- type every sequence of up to three letters and check that the Unicode that comes out is well formed;
- take back whole words key by key, and compare with having typed less;
- look into memory to see that buffers have been erased;
- drive the keyboard through the real text services of Windows, password fields included;
- register the keyboard and remove it again, with a scratch key in place of the computer's registry;
- start a process in Studio's sandbox and have it try to reach the network, files, settings and other programs;
- compare the key map, the typing guide, the website and all examples with what the engine does;
- follow every link within the website, and see to it that nothing there comes from elsewhere.

## Project status

Version 0.1.3. See the [changelog](CHANGELOG.md) for what is new.

- [x] Keyboard for Windows, 64-bit and 32-bit
- [x] Studio, with practice, key map and settings
- [x] An installer that also updates and removes, and a small one without Studio
- [x] Website, with the keyboard to try
- [ ] Used day to day in many applications. **Reports are welcome**
- [ ] Signed installer
- [ ] Linux: the IBus engine and the Fcitx5 addon compile, but have not been run

## Contributing

Pihatu gets better with every word that comes out wrong and is reported.

| You want to | |
| --- | --- |
| Report a word that comes out wrong | [Open an issue](../../issues/new) with what you typed, what you got, and what you wanted |
| Report an application Pihatu does not work in | The same, with its name and version |
| Report a security problem | Privately, please: [SECURITY.md](SECURITY.md) |
| Change the code, the scheme or the website | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Find help | [SUPPORT.md](SUPPORT.md) |

Everyone is welcome who is welcoming to others. The [code of conduct](CODE_OF_CONDUCT.md) says what that means.

## Terms, privacy and licence

| | In short |
| --- | --- |
| [Licence](LICENSE) | MIT. Use it, change it, pass it on, and leave the notice in |
| [Terms of use](TERMS.md) | Free for any purpose, without a guarantee. They take nothing away from the licence |
| [Privacy policy](PRIVACY.md) | Pihatu collects nothing |
| [Code of conduct](CODE_OF_CONDUCT.md) | The Contributor Covenant 2.1 |
| [Security policy](SECURITY.md) | How to report a hole, and what is known |

The first three are also in Studio, under *Legal*, and all of them are on the website.

[MIT](LICENSE) © 2026 The Pihatu contributors. Use it, change it, pass it on.

Studio contains GPUI (Apache-2.0) and other crates under permissive licences. The installer brings their notices
along, as `THIRD-PARTY-NOTICES.txt`. They have to stay with `pihatu-studio.exe` wherever it goes.

## Acknowledgements

- [GPUI](https://gpui.rs), by the makers of Zed, draws Studio.
- [windows-rs](https://github.com/microsoft/windows-rs) lets Rust speak to Windows.
- [WiX Toolset](https://wixtoolset.org) makes the installer.
- [Yaldevi](https://github.com/mooniak/yaldevi-font), the typeface of the website, was drawn in Sri Lanka for Sinhala and
  Latin alike.
- The [Contributor Covenant](https://www.contributor-covenant.org) is our code of conduct.
- The Singlish keyboards of the [m17n database](https://www.nongnu.org/m17n/) showed what people expect of `t` and
  `th`.
- [Marc Durdin](https://marc.durdin.net/2017/07/substituted-layouts-in-text-services-framework/) wrote down what
  Windows does with the layout beneath an input method.

<div align="center">
<br>
<sub>Light as a feather · පිහාටුවක් සේ සැහැල්ලු</sub>
</div>
