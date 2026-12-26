# Troubleshooting

## Rainy Lens does not start
Confirm `lexicon.sqlite3` sits next to `rainy-lens.exe`. Rebuild it with `python scripts/build_pack.py --drafts`. If Windows reports a damaged pack, replace the file from a fresh install. Startup failures are written to `rainy-lens.log` beside the executable and shown in a RAINY LENS dialog. If the window is already open, launching again restores that instance.

## No overlay appears
Turn the power button on, choose Auto, and focus the target window. Press Ctrl+Alt+J to rescan. Enable OCR if the app does not expose UI Automation names. Check `exclude.txt` if the process was excluded. If the trial expired or the license is unverified, open **Лиценз / Идэвхжүүлэх...** from the tray or gear menu. Auto stays paused while the session is locked or the license is not allowed.

## Trial or license
The first launch needs a one-time internet connection to start the 3-day trial. The signed token lives in `%LOCALAPPDATA%\RainyLens\license.json`. Activate `RAINY-XXXX-XXXX-XXXX` in the license dialog. An active license can run offline for 14 days after the last successful check. CLI dictionary lookup does not need a license. Contact RAINY STUDIO at business@rainy.studio or 90220101.

## OCR errors
Enable OCR and select the correct source language. Install the matching Windows OCR language pack for native recognition. For English the x64 installer can also use Tesseract Fast when Windows OCR is unavailable or finds no words. A missing fallback can be restored by reinstalling the x64 package. The core ZIP and x86 build use Windows OCR alone. Screen images stay in memory.

## AI translation is unavailable
AI is x64 only. Use Start → Rainy Lens → Install or check AI, then enable AI in settings. The worker recovers after a timeout; if it keeps failing, reinstall the pack. Installer failures are recorded in `ai-install.log` in the install directory.

## Hotkeys do nothing
Another program may own Ctrl+Alt+A/J/K/O/Q. Close that program or use the panel.

## Uninstall leaves files
Quit with Ctrl+Alt+Q first. Settings, glossary, exclusions, cache and logs live in the install directory and are removed with the uninstaller.
