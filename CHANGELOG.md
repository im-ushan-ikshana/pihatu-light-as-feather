# Changelog

All notable changes to Pihatu are documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com), and the project follows [Semantic Versioning](https://semver.org).

## [0.1.7] - 2026-12-26

### Added

- Contact by email, for questions and confidential reports. The address is in the support page, the security policy, the
  code of conduct, the terms of use and the privacy policy.
- Published releases on GitHub.

### Changed

- New design of the website. All pages share one layout, lead to each other and are illustrated with drawings of Sri
  Lankan landscapes that gain colour when you point at them.
- The website links to the source code.
- The privacy policy describes how emails are handled.

## [0.1.6] - 2026-12-26

### Added

- Online editor on the website, for texts of up to 10,000 characters.

### Changed

- New design of the website. The typing demo shows its limit and links to the online editor.
- The terms of use state more clearly that Pihatu is open source, is provided without warranty, and that contributors
  and code owners are not liable for errors or damage.

### Security

- The practice area of Studio and the typing demo accepted invisible characters, such as those that reverse the
  direction of text. A shared filter now removes them. The keyboard itself was not affected.

## [0.1.5] - 2026-12-26

### Fixed

- Updating or removing Pihatu while applications were using the keyboard showed the error 2803. The installer now lists
  these applications and continues without closing them. The error did not affect the result of the installation.
- Silent updates (`/qn`) closed all applications that were using the keyboard.

## [0.1.4] - 2026-12-26

### Changed

- Revised the texts of the website, the documentation, the installers and Studio.
- Clarified the terms of use and the privacy policy. Their substance is unchanged.

## [0.1.3] - 2026-12-26

### Added

- Pihatu Mini, an edition without Studio. Installing one edition replaces the other and keeps the settings.

## [0.1.2] - 2026-12-26

### Added

- [Terms of use](TERMS.md) and [privacy policy](PRIVACY.md), also available in Studio.
- Website with an interactive typing demo.

### Fixed

- The status panel in Studio stayed open after switching to another page.

## [0.1.1] - 2026-12-26

### Changed

- The key map now follows the established Singlish conventions: `t` is ට, `th` is ත, `d` is ඩ and `dh` is ද. As a
  result, ඳ is `ndh`, ඬ is `nd`, ථ is `Th`, ධ is `Dh`, ඨ is `T` and ඪ is `D`.

### Added

- Repair function for the Windows keyboard list in the settings of Studio.

### Fixed

- Punctuation keys could insert Sinhala letters.
- Sinhala could be listed twice in the Windows keyboard list.
- Punctuation and the key map search did not work in Studio while Pihatu was the active keyboard.

## [0.1.0] - 2026-12-26

### Added

- Sinhala keyboard for 64-bit and 32-bit applications on Windows 10 and 11.
- Tray icon with quick settings.
- Pihatu Studio with practice area, key map and settings.
- Typing guide.
- Windows installer.
