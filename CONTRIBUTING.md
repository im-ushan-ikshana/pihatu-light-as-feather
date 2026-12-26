# Contributing to Pihatu

Thank you for helping. You do not have to write code: a word that comes out wrong is as useful a report as any.

## Reporting a word or an application

[Open an issue](../../issues/new) and say

1. what you typed, letter by letter, such as `oyaata`,
2. what you got,
3. what you wanted,
4. where, if it only happens in one application: its name and version.

The version of Pihatu is under *Settings → Apps → Installed apps*.

> [!CAUTION]
> Please do not paste anything private into an issue. A single word is enough. Security problems go to
> [SECURITY.md](SECURITY.md) instead.

## Changing the code

You need [Rust](https://rustup.rs), and on Windows the Visual Studio build tools with a Windows SDK. How it all fits
together is in the [README](README.md#architecture).

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

Studio is a workspace of its own, so do the same in `pihatu-studio`.

### Changing which keys make which letter

1. Edit `RULES` in `pihatu-core/src/keymap.rs`. A sequence that is there twice does not compile.
2. Add words that show the change to `pihatu-core/tests/transliteration.rs`.
3. Bring the typing guide up to date. The key map in Studio follows by itself.

   ```sh
   PIHATU_BLESS=1 cargo test -p pihatu-core --test guide
   ```

   In PowerShell: `$env:PIHATU_BLESS = 1; cargo test -p pihatu-core --test guide; $env:PIHATU_BLESS = $null`
4. Update the tables in the [README](README.md#typing).

The scheme is Singlish: letters are typed the way they sound. A change that surprises those who know it needs a good
reason.

### Changing the website or a legal text

The website is the folder `web`, just as it is: open `web/index.html` in a browser, or put the folder on any server.
Most of it is written by hand. The rest comes from elsewhere and must not be changed in `web`:

| In `web` | Comes from | Bring it up to date with |
| --- | --- | --- |
| `terms.html`, `privacy.html` and the other texts, `guide.html`, top and bottom of the front page | `TERMS.md`, `PRIVACY.md` …, `assets/guide.html` | `PIHATU_BLESS=1 cargo test -p pihatu-settings --test site` |
| What is in the head of the pages for search engines and messengers, `robots.txt`, `sitemap.xml`, `llms.txt`, `site.webmanifest` | the pages, and `pihatu-settings/tests/site.rs` | the same |
| `assets/engine.js`, `download/`, which is not kept in Git | the engine, `dist` | `tools\site.ps1`, which the installer's build runs |
| pictures of the feather and the keyboard, `assets/landing.js` | `tools/feather` | see `tools/feather/README.md` |

The questions and answers on the front page also go into `llms.txt` and the data for search engines. Keep them plain
text, and true. Nothing goes in there that is not on the page, and there are no made-up ratings.

A legal text that changes in substance gets a new date at its top, and an entry in the changelog. Studio shows the
same files, so it needs a new build.

### House rules

- **No network.** Not in the keyboard, not in Studio, not "only to check for updates". A test keeps networking crates
  out.
- **Nothing that is typed is written down,** and that includes logs, error messages and panics.
- **The engine stays as it is:** `no_std`, without allocations, and without `unsafe`.
- **Every `unsafe` block says why it is sound.** Clippy insists.
- **Nothing in the keyboard may panic outwards or block.** It runs inside other people's applications.
- **An error tells the user** what did not work and what to do about it.
- **New dependencies** need a reason, above all in the keyboard, which has 19.

### Pull requests

Be kind: the [code of conduct](CODE_OF_CONDUCT.md) applies. One change at a time, with a test that fails without it. Say what it is for; the code says what it does. By
contributing you agree that your work is published under the [MIT licence](LICENSE).

## Releasing

1. Set the version in `Cargo.toml` and `pihatu-studio/Cargo.toml`, and run `cargo update --workspace` in both places.
2. Write down what is new in [CHANGELOG.md](CHANGELOG.md), and change the version in the README.
3. Run all tests on a real computer. Those that need a desktop do not count on GitHub.
4. Commit, tag, and push both:

   ```sh
   git tag v0.1.3
   git push origin master v0.1.3
   ```

   Only a tag like this one, on `master`, starts the [build](.github/workflows/build.yml). Anything else is ignored, and
   so is a tag that does not match the version.
5. The build makes both installers and the website. As soon as it is through, the [website](.github/workflows/website.yml)
   goes online by itself, with these installers. The same installers are in the draft of the release: install them over
   the previous version, type in a few applications, change from one edition to the other, and remove it again.
6. Publish the draft.

The website only ever moves on to a newer version. Running an old build again does not bring the old one back.

Where the website is, the build learns from GitHub Pages, also if that changes to a domain of its own. As long as the
repository is private, the website does not link to it, since nobody could follow. The first version tagged after it has
become public does.
