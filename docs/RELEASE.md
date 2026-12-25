# Release packaging and signing

Rainy Lens `v1.0.0` is the production Windows release. The GitHub Release attaches `Rainy-Lens-Setup.exe` and `SHA256SUMS.txt`.

## One-step GitHub Release

`.github/workflows/release.yml` builds, verifies, and publishes the production installer.

1. Merge the release commit to `main`.
2. Create the GitHub Release in either way:
   - Push a tag: `git tag v1.0.0 && git push origin v1.0.0`
   - Or run **Actions → Release → Run workflow** (`workflow_dispatch`) and keep the default tag `v1.0.0`.

The workflow runs on `windows-2022`. It checks formatting, Clippy, Python tests, the lexicon pack, and Rust tests. It then builds x64 and x86 MSVC binaries, verifies system-only PE imports, optionally Authenticode-signs the binaries and installer, stages NSIS, silently installs, checks the installed lookup and isolated AI imports, smoke-tests the GUI, uninstalls, writes `SHA256SUMS.txt` after signing, uploads the workflow artifacts, and creates or updates the GitHub Release for that tag.

Unsigned CI builds stay unsigned when signing secrets are absent. `scripts/sign_windows.py` prints `Signing skipped` and exits 0.

## Unsigned CI builds

Pull request and branch CI builds stay unsigned when signing secrets are absent. `scripts/sign_windows.py` prints `Signing skipped` and exits 0.

## GitHub Secrets

Add these repository secrets before a signed release:

| Secret | Purpose |
|---|---|
| `WINDOWS_CERT_PFX_BASE64` | Base64 encoding of the Authenticode PFX file |
| `WINDOWS_CERT_PASSWORD` | Password for that PFX |

Create the base64 value with:

```text
# Windows PowerShell
[Convert]::ToBase64String([IO.File]::ReadAllBytes('codesign.pfx'))

# Linux
base64 -w0 codesign.pfx
```

The Windows and Release workflows sign `rainy-lens.exe` for x64 and x86, then sign `Rainy-Lens-Setup.exe`. SHA-256 checksums are written after signing.

## Local signed build

```text
set WINDOWS_CERT_PFX=C:\certs\codesign.pfx
set WINDOWS_CERT_PASSWORD=********
python scripts/sign_windows.py target\release\rainy-lens.exe
python beta/stage.py target\release\rainy-lens.exe - target\i686-pc-windows-msvc\release\rainy-lens.exe
makensis beta\setup.nsi
python scripts/sign_windows.py dist\Rainy-Lens-Setup.exe
```

Signing uses `signtool sign /fd sha256 /td sha256 /tr http://timestamp.digicert.com`. Temporary PFX files are deleted after each run. Verify with `signtool verify /pa`.
