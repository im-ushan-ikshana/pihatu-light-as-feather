# Contributing to Pihatu

Thank you for your interest in Pihatu. Bug reports, compatibility reports, documentation and code are all welcome.
Please follow the [code of conduct](CODE_OF_CONDUCT.md).

## Reporting issues

Use the [issue forms](../../issues/new/choose). For an incorrect transliteration, please include the keys you typed (for
example `oyaata`), the actual result and the expected result. For problems in a specific application, include its name
and version.

> [!CAUTION]
> Issues are public. Do not include personal or confidential text. Report security vulnerabilities as described in
> [SECURITY.md](SECURITY.md).

## Development setup

Install [Rust](https://rustup.rs) 1.88 or later. On Windows, you also need Visual Studio Build Tools with a Windows SDK.
The [README](README.md#architecture) describes the architecture.

Run these checks before you open a pull request:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Studio is a separate workspace. If you change it, run the same commands in `pihatu-studio`.

### Changing the key map

1. Edit `RULES` in `pihatu-core/src/keymap.rs`. Duplicate key sequences are rejected at compile time.
2. Add test words to `pihatu-core/tests/transliteration.rs`.
3. Regenerate the typing guide:

   ```sh
   PIHATU_BLESS=1 cargo test -p pihatu-core --test guide
   ```

   In PowerShell: `$env:PIHATU_BLESS = 1; cargo test -p pihatu-core --test guide; $env:PIHATU_BLESS = $null`
4. Update the tables in the [README](README.md#typing).

Pihatu follows the established Singlish conventions. Changes that deviate from them need a clear justification.

### Changing the website or the legal texts

The website is in `web`. Some files are generated and must not be edited directly:

| Generated files | Source | Command |
| --- | --- | --- |
| Legal and support pages, `guide.html`, page metadata, `robots.txt`, `sitemap.xml`, `llms.txt`, `site.webmanifest` | Markdown files in the root folder, `assets/guide.html`, `pihatu-settings/tests/site.rs` | `PIHATU_BLESS=1 cargo test -p pihatu-settings --test site` |
| `assets/engine.js`, `download/` | `pihatu-ffi`, `dist` | `tools\site.ps1` |
| Feather and keyboard images, `assets/landing.js` | `tools/feather` | See [`tools/feather/README.md`](tools/feather/README.md) |

Update the effective date at the top of a legal text when its meaning changes, and add an entry to the changelog.

### Guidelines

- **No network access**, neither in the keyboard nor in Studio.
- **No logging of user input**, including in error messages and panics.
- **`pihatu-core`** remains `no_std`, without allocation and without `unsafe`.
- **`unsafe` blocks** need a `SAFETY` comment. This is enforced by Clippy.
- **The keyboard** runs inside other applications and must neither panic across the COM boundary nor block.
- **Error messages** state what failed and what the user can do about it.
- **New dependencies** need a justification, especially in the keyboard.

### Pull requests

Keep pull requests focused on one change, describe its purpose, and include a test where possible. By contributing, you
agree that your work is licensed under the [MIT licence](LICENSE).

## Release process

1. Update the version in `Cargo.toml` and `pihatu-studio/Cargo.toml`, and run `cargo update --workspace` in both
   workspaces.
2. Update `CHANGELOG.md` and the version in the README.
3. Run all tests on a local Windows computer, and test the installers that `installer/build.ps1` creates. Some
   integration tests need an interactive desktop, which hosted runners do not provide.
4. Commit the changes, then create and push the version tag:

   ```sh
   git tag v<version>
   git push origin master v<version>
   ```

5. The [Build](.github/workflows/build.yml) workflow creates both installers and publishes the release. The website is then
   [deployed](.github/workflows/deploy-website.yml) with the new installers.

### Updating only the website

Changes to the website that do not affect the app do not need a new build. Push a tag that starts with `web-`:

```sh
git tag web-2026-12-26
git push origin master web-2026-12-26
```

The [Website](.github/workflows/website.yml) workflow rebuilds the website from this commit and keeps the installers that
are currently online.

| Tag | Builds the installers | Updates the website | Requirements |
| --- | :---: | :---: | --- |
| `v1.2.3` | ✓ | ✓ | On `master`, matches the version in `Cargo.toml` |
| `web-*` | – | ✓ | On `master`, version in `Cargo.toml` already released |

Pushes without a tag do not start any workflow, and the website is never replaced by an older version. The legal texts
are also part of the app. If you change `TERMS.md` or `PRIVACY.md`, publish a new version.
