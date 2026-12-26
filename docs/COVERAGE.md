# Rainy Lens coverage matrix

This matrix describes Rainy Lens 1.2.0. It is not a claim of universal application or language support.

| Surface | Status | Notes |
|---|---|---|
| English UI labels | Supported | Built-in captions plus compiled SQLite lexicon |
| Russian, Chinese, Japanese, Korean menus | Partial | Expanded common-menu glossary; other strings stay original |
| Mixed-script labels with English selected | Partial | Script detection chooses EN/RU/ZH/JA/KO lookup |
| Auto overlay | Supported | Cached UI Automation names for buttons, menus, tabs, lists, trees, headers, tooltips, links, and short glossary text |
| Popup menus and flyouts | Supported | `#32768`, Office `NetUIHWND`, WinUI/XAML popups, Chromium menu windows, and related floating tool panels |
| Professional toolbars and panels | Partial | Dockable toolbars, outliners/trees, and property-grid captions; canvas/viewport and numeric fields stay uncovered |
| Office ribbon OCR | Optional | Top band only, known captions |
| Hover / Region | Supported | Pointer lookup; OCR fallback when enabled |
| Documents, web pages, games, custom viewports | Partial | Hover/Region/OCR only; no injection or protected capture |
| Password fields | Excluded | Skipped by UI Automation checks |
| User exclusions | Supported | `exclude.txt` process names |
| User terminology | Supported | `glossary.txt` overrides captions and lexicon |
| Offline English AI | Optional x64 | Local CTranslate2 worker after pack install |
| Mongolian traditional vertical script | Unsupported | Requires separate validation |
| Linux / macOS / ARM64 | Unsupported | Evaluated later |

## Desktop software categories

Rainy Lens 1.2.0 expands captions and lexicon rows for common menus, panels, toolbars, settings, and dialogs in these categories. Coverage is dictionary-first and depends on the app exposing UI Automation names.

| Category | Representative apps |
|---|---|
| Office and documents | Word, Excel, PowerPoint, Outlook, OneNote, Access, Acrobat Reader/Pro, WPS Office, LibreOffice |
| Web browsers | Chrome, Edge, Firefox, Opera, Brave, Safari, Vivaldi, Tor Browser |
| Communication | Messenger, Telegram, WhatsApp, Viber, Discord, Zoom, Teams, Slack, WeChat, Signal |
| Graphic design and photo | Photoshop, Illustrator, Lightroom, InDesign, CorelDRAW, Canva, Figma, GIMP, Krita, Paint.NET, Inkscape, Paint |
| Video and audio | Premiere Pro, After Effects, DaVinci Resolve, CapCut, Filmora, Final Cut Pro, OBS Studio, VLC, KMPlayer, PotPlayer, Audacity, FL Studio, Audition, Spotify, Ableton Live |
| Architecture, engineering, and 3D | AutoCAD, Revit, SketchUp, Blender, 3ds Max, Maya, SolidWorks, Fusion, Archicad, Lumion, MATLAB, Cinema 4D |
| Software development | VS Code, Visual Studio, Notepad++, IntelliJ IDEA, PyCharm, Android Studio, GitHub Desktop, Docker Desktop, Postman, Unity, Unreal Engine, Godot |
| File, system, and PC management | WinRAR, 7-Zip, CCleaner, TeamViewer, AnyDesk, RustDesk, IDM, PowerToys, Google Drive, OneDrive, Dropbox |
| Security and antivirus | Microsoft Defender, Avast, ESET NOD32, Malwarebytes, Kaspersky |
| AI tools | ChatGPT, Claude, Microsoft Copilot, LM Studio, Ollama |

Custom-drawn canvases, 3D viewports, timelines drawn as pixels, and games often expose little or no UI Automation text. Those surfaces stay on Hover, Region, or optional OCR.

Windows OCR uses the matching language pack. The x64 installer also includes an offline English Tesseract Fast fallback. The standalone core and x86 builds rely on Windows OCR. Translation quality depends on draft lexicon entries and optional model output.
