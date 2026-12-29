# Development

How to build موسوعة طالب الحديث (Talib al-Hadith) from its source, test it and make a release. To install the program, see the
[README](../README.md).

## Build from source

You need, on Linux:

- [Rust](https://rustup.rs) (the version in `rust-toolchain.toml` installs itself) and Node.js 22 with npm;
- a C compiler, WebKitGTK 4.1 and GTK 3 (Arch: `base-devel webkit2gtk-4.1`; Debian and Ubuntu: `build-essential
  libwebkit2gtk-4.1-dev librsvg2-dev libssl-dev`);
- the data: `content.db` and the folder `index/`, in `data/`. They are not in git: `scripts/get-data.sh` fetches
  them from the release `data-1` and checks them; [data/SOURCE.md](../data/SOURCE.md) says how to do it by hand.

```sh
scripts/build.sh --app    # the app alone
scripts/run.sh            # starts it
```

The first build also installs the npm packages and packs `data/`, in a few minutes; the first start prepares the data in
`~/.local/share/org.talib.hadith`.

## The packages

`scripts/build.sh <folder>` makes the five for Linux and Windows and their SHA-256 sums. It needs `docker`, in which they are
built, and `bsdtar`, to look through the result. Arch's package is the .deb repacked, by `packaging/aur/PKGBUILD`.

A step at a time, for one system only:

```sh
scripts/build.sh --only shared <folder>     # what the packages share: the npm packages, the window and the packed data
scripts/build.sh --only linux <folder>      # .deb, .rpm and AppImage; or: windows
scripts/build.sh --only arch <folder>       # Arch's, of the .deb in that folder
```

## macOS

One .dmg for Apple Silicon and Intel, for macOS 13 or later. `release.yml` builds and tries it on GitHub's Macs, and a release does
not wait for it (below). On a Mac of one's own, which needs Xcode's command line tools (`xcode-select --install`), [Rust](https://rustup.rs), Node.js 22 with npm,
`zstd` (`brew install zstd`) and about 15 GB free:

```sh
scripts/build-macos.sh <folder>                # fetches the data (600 MB) when it is not there, and makes the .dmg
scripts/test-macos.sh <file.dmg> <folder>      # tries it: what is in it, and two starts of the app, on a Mac without its data
```

The .dmg is signed «ad hoc» (`signingIdentity` `-` in `app/src-tauri/tauri.macos.conf.json`), without a developer account:
Apple Silicon runs no program that has no signature at all. It is not notarized, so macOS asks its user to allow it once.

## Android

`scripts/build-android.sh <folder>` makes the two packages, `arm64` for phones and tablets and `x86_64` for the emulator, and
their SHA-256 sums, in a container that holds Google's SDK and NDK; only `docker` is needed. The data is not in them: the app
fetches the archive of `data-1` at its first start. The lowest version is Android 10 (`minSdk` in
`app/src-tauri/gen/android/app/build.gradle.kts`).

Android installs only signed packages, and an update only when it has the same signature. `scripts/sign-android.sh` signs with
the release key, which is in a KeePassXC database and never on GitHub. The key is never a file on the machine: it goes from
KeePassXC into the container's memory. `scripts/apk-same.py` then checks, outside the container, that the signed package is the
unsigned one and a signature, and nothing else. To try a build in the emulator, no key is needed:

```sh
scripts/build-android.sh --test      # signed with a throwaway key
scripts/android-emulator.sh start    # the emulator, in its container; the file says the rest
```

## Tests

```sh
scripts/check.sh     # the linters and the fast tests: Rust, the window, the e2e suites' style
```

The e2e suites are Robot Framework's. They read `data/`; those of the window (`e2e/*/ui`) also need `tauri-driver` and
`WebKitWebDriver`:

```sh
python3 -m venv .venv && .venv/bin/pip install -r e2e/requirements.txt    # once
scripts/build.sh --app
.venv/bin/python -m robot --exclude ui --outputdir e2e/results/x e2e      # those on talib-cli
e2e/run-ui.sh search/ui                                                   # those of the window: a folder, or all
```

## On GitHub

- `.github/workflows/check.yml` runs the three parts of `scripts/check.sh` at every push and pull request, without the data.
- `.github/workflows/release.yml` makes a release. It is started by hand (Actions, release, Run workflow) or by a tag
  `v<version>`, builds the five packages by the steps above and puts them, with their sums, on a **draft** release with the text
  of `.github/release-notes.md` and the version's changes, from `CHANGELOG.md`, in it
  (`scripts/release-notes.sh`). Nobody sees the draft until it is published on its page.
  - The package for macOS is built and tried there too, on a Mac, and is added to the draft when that went well, with the lines of
    the two texts that name macOS. When it fails the draft is without it and without them. The run's artifact `tried-macos` has the
    app's logs and pictures of the screen.
  - Started with `systems` = `macos` (`gh workflow run release.yml -f systems=macos`), it builds and tries that package alone and
    makes no draft. It takes an Intel Mac; `-f mac=macos-15` takes an Apple Silicon one, of which
    GitHub often has none free.
  - When one of the other systems fails there is no draft; the packages of the others stay with the run for three days, and «Re-run failed
    jobs» builds the one that failed and makes the draft.

To make a release:

1. Raise `version` in `Cargo.toml`, `app/src-tauri/tauri.conf.json` and `app/ui/package.json`, `_ver` in
   `packaging/aur/PKGBUILD`, and the names of the files in the README's download links.
2. Write the version's section in `CHANGELOG.md`, `## <version>`, in Arabic and for the program's users: the program shows it to
   them when they look for updates. The workflow stops at once without it.
3. Push, and start the workflow.
4. Build the Android package of the same commit, sign it, and add it and its sum to the draft; the key stays on your machine, so
   the workflow cannot do it. A .dmg built by hand from the same commit is added in the same way, and the
   text then made again: `scripts/release-notes.sh <version> --macos`, given to `gh release edit --notes-file`:

   ```sh
   scripts/build-android.sh <folder>
   scripts/sign-android.sh <database.kdbx> <folder>/talib_<version>_android-arm64-unsigned.apk <folder>/talib_<version>_android_SHA256SUMS
   cd <folder>
   gh release download v<version> --pattern 'talib_<version>_SHA256SUMS'
   sha256sum talib_<version>_android-arm64.apk >> talib_<version>_SHA256SUMS
   gh release upload v<version> --clobber talib_<version>_android-arm64.apk talib_<version>_SHA256SUMS
   ```

5. Look at the draft, try its packages, and publish it.
6. Update the AUR package.

The data is on a release of its own, `data-1`, which the workflow fetches. If the data changes: put the new sums in
`data/SOURCE.md`, make the archive with `scripts/data-archive.sh <folder>`, and attach it to a new release (`data-2`, the name
being in `data/SOURCE.md` and the two scripts).

## The AUR

`talib-hadith-bin` on the AUR is `packaging/aur/PKGBUILD` with the sha256 of the release's .deb. It is updated by hand: pushing
from GitHub would mean keeping the AUR's SSH key there.

The first time, with your SSH key in your AUR account, clone its repository beside this one and set the author of its commits
in it:

```sh
git clone ssh://aur@aur.archlinux.org/talib-hadith-bin.git ../talib-hadith-bin
git -C ../talib-hadith-bin config user.name <name>
git -C ../talib-hadith-bin config user.email <address>
```

At every release, once it is published (the sum is read from it):

```sh
scripts/aur.sh ../talib-hadith-bin          # writes PKGBUILD and .SRCINFO there, and commits
git -C ../talib-hadith-bin push
```

## Layout

| Folder | What is in it |
|---|---|
| `crates/talib-core` | the reads, the search, the user's data; `schema/schema.json` describes every table of `content.db` |
| `crates/talib-api` | the `/v1` API, the only way to the content |
| `crates/talib-cli` | the command line and the data's tools |
| `crates/talib-mapped` | the read-only file mapping |
| `app/ui` | the window (Vue, TypeScript) |
| `app/src-tauri` | its shell (Tauri); `gen/android` is the Android project |
| `e2e` | the tests on the real app and the real data |
| `packaging`, `scripts` | the packages, the builds, the data's archive, the icon and the fonts |
| `.github` | the checks and the release on GitHub |
