# Preparing a build

Run commands from the project root. Nothing is published. The notarization step submits the signed DMG to Apple. The version comes from Cargo.toml. Use a separate version for each public build.

## Windows

On a Linux host install the Windows GNU LLVM Rust targets, an LLVM-MinGW toolchain with target-prefixed windres, NSIS 3, Python 3 and sha256sum. Configure Cargo to use the corresponding clang drivers. The build host needs its own C linker as well.

```sh
rustup target add x86_64-pc-windows-gnullvm aarch64-pc-windows-gnullvm
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
export CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_LINKER=aarch64-w64-mingw32-clang
export NANSHE_PUBLIC_RELEASE=1
bash packaging/windows.sh x64
bash packaging/windows.sh arm64
(cd builds/0.1.0-preview.6 && sha256sum -c *.exe.sha256)
```

Each installer includes a native application executable, the license and target-specific notices. Setup uses a common x86 bootstrapper. Verify the application architecture separately from the bootstrapper. Both installers are unsigned. Before distribution test installation, launch, updates and removal in separate clean Windows environments. Check all four languages, the sample, a destination collision and an input file with a non-ASCII name.

## Apple silicon

Use an Apple silicon Mac running macOS 13 or later with Xcode Command Line Tools (including Swift), stable Rust and Python 3. The bundle declares CSV, TSV and plain text for Finder’s Open With menu.
For local testing, run `bash packaging/macos.sh`. The unsigned `-local.dmg`
contains an ad hoc signed app. Keep it separate from distribution builds.

For distribution, set `NANSHE_APP_IDENTITY` to the full Developer ID Application
name from `security find-identity -v -p codesigning`. Export `NANSHE_NOTARY_PROFILE`
with the name of an existing Keychain profile for the same team, or create one
with `xcrun notarytool store-credentials`.

```sh
set -e
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
file="nanshe-$version-macos-arm64.dmg"
bash packaging/macos.sh --sign "$NANSHE_APP_IDENTITY"
bash packaging/notarize.sh "builds/$version/$file"
(cd "builds/$version" && shasum -a 256 -c "$file.sha256")
```

Signing enables the hardened runtime and timestamps the app and DMG. The build
refuses to overwrite an existing image or checksum. If authentication fails,
retry just the notarization step. To resume an interrupted wait, pass the
printed submission UUID as the second argument to `notarize.sh` with the same DMG.

After Apple accepts the submission, the script staples and validates the ticket,
checks Gatekeeper for both the DMG and the enclosed app, then writes the final
checksum. Test installation, launch and export on a clean Mac before publishing
the DMG and its matching `.sha256` file.

## Site and GitHub Wiki

Run `python3 tools/preview.py` with Python 3.11 or newer to generate both archives in **builds** and check local site links. The site archive includes its source download. The Wiki archive contains the pages and sidebar.

- Run `python3 tools/site.py` before serving or publishing the **site** directory. This builds all four pages and an offline example from synthetic data. It also creates the ignored downloadable source ZIP. The generated ZIP is for the local Windows preview only. To preview, open site/index.html in a browser. Cloudflare Pages publishes the tracked **site** directory on pushes to main. Public downloads link to the matching GitHub release and source tag.
- Run `python3 tools/wiki.py`. It checks relative documentation links and prepares GitHub Wiki Markdown in **builds/wiki**. The repository copies use relative links for offline reading. For the initial publication, create the first GitHub Wiki page as **Home** with only `nanshe` in the body. The **Initialize user guide** workflow checks for a single initial commit with just that placeholder, then publishes the generated files. For later updates, review changes in a fresh clone of the separate Wiki repository before pushing.
- Check the license notices, artwork permissions, expected repository address, package checksums and release status before public distribution. Keep documentation, download links and screenshots in sync with each release.

The notices script reads the locked dependency graph from Cargo's local registry. Its fallback notices are in packaging/licenses. Use `NANSHE_PUBLIC_RELEASE=1` to stop on missing notices. Review notices for the target toolchain separately.

## Windows preview candidate

After building both installers, run `python3 tools/preview.py --windows`. This verifies their hashes and stages the preview under `builds/<version>/`. Serve the staged site over loopback HTTP to exercise the downloads. For this version, run `python3 -m http.server 8000 --bind 127.0.0.1 --directory builds/0.1.0-preview.6/site` and open [the local preview](http://127.0.0.1:8000/). Direct file URLs can prevent browser downloads. The versioned site archive carries the installers, their checksums and the source download. The sibling Wiki archive is for the separate GitHub Wiki repository. Publish both installers, their individual .sha256 files and SHA256SUMS. SHA256SUMS covers both installers.

Before publishing, validate both installers on native Windows, including an upgrade and removal. Check the release notes and all four download pages together. No script creates a GitHub release or publishes a site.
