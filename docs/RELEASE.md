# Release packaging and signing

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

The Windows workflow signs `rainy-lens.exe` for x64 and x86, then signs `Rainy-Lens-Setup.exe`. SHA-256 checksums are written after signing.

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
