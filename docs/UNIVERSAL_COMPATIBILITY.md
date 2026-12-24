# Universal compatibility specification

Status: requirements only. No application compatibility has been validated.

## Coverage
Windows 10/11 x64 desktop applications: Win32, WinForms, WPF, WinUI, UWP, Qt, GTK, Java, Delphi, Electron, browsers, CAD, office, design, scientific software, PDF viewers, scanned documents, remote desktop clients, visible video captions and permitted games. Include mixed DPI, multi-monitor, HDR, rotated displays, RTL, CJK, Cyrillic and mixed scripts. Other operating systems require separate platform adapters and qualification.

## Extraction cascade
Prefer UI Automation semantic text, then MSAA legacy accessibility where appropriate, then changed-region OCR, then optional higher-accuracy OCR. Context correction must preserve source evidence and never silently invent text. Use confidence thresholds and original-text fallback. Detect capabilities per window rather than relying on application names. Never inject code, hook private rendering internals, bypass anti-cheat, DRM or protected capture. Secure desktop, protected video, exclusive fullscreen and inaccessible surfaces may be unsupported. Offer borderless/windowed mode or manual region capture only where permitted.

## Presentation
Non-activating click-through overlay, clipped to visible target geometry, synchronized with scrolling, menus, popups, resize, occlusion and focus. Preserve controls, shortcuts, text selection, input and accessibility. Never modify original files or application binaries. Handle long translations with wrapping or hover labels; use readable backing plates when exact background reconstruction is unreliable. Hide stale or low-confidence translations. Support instant original reveal and per-app exclusions.

## Language and content
Separate OCR script coverage from translation language coverage. Mongolian Cyrillic first-class; traditional Mongolian vertical script requires separate validation. Preserve numbers, units, paths, formulas, code, placeholders and shortcut keys. Translate visible captions, not audio, in initial scope. Document unsupported languages and scripts; never promise all languages without evidence.

## Compatibility qualification
Maintain a versioned matrix of app/version, UI framework, OS, GPU, DPI, capture method, extraction method, language pair, workflow, result and evidence. Test Office, AutoCAD, SolidWorks, Photoshop, Blender, SPSS, MATLAB, VS Code, Chrome, Firefox, PDF viewers, remote desktop and permitted windowed games. Test menus, modal dialogs, tooltips, scrolling, rapid window switching, multi-monitor, scaling, protected surfaces and resource pressure. Classify each as verified, partial, unsupported or untested. No application may be advertised as verified without reproducible tests.

## Release gates
Zero known critical focus/input interference, privacy leakage or stale-overlay defects in qualified workflows. Measure text coverage, OCR CER, human-reviewed translation adequacy, end-to-end latency, CPU and memory per workload. Degrade safely to original text when resource or confidence limits are exceeded. Universal compatibility is a design goal, not a guarantee. No production implementation until architecture review and benchmark gates.
