# RAINY LENS 0.1 · Windows x64

Туршилтын хувилбар. ZIP файлыг бүрэн задлаад rainy-lens.exe нээнэ.
lexicon.sqlite3 файлыг программтай нэг хавтсанд байлгана.

1. Эхний цонхыг OK дарж хаана.
2. Англи хэлтэй программын File эсвэл Save товч дээр хулганаа хөдөлгөөнгүй байрлуулна.
3. Ctrl + Alt + J дарна. Заагчийг хөдөлгөхөд орчуулга арилна.
4. Ctrl + Alt + Q дарж гарна. Устгахдаа гарсны дараа хавтсыг устгана.

Орчуулгуудыг хүн бүрэн хянаагүй. Нууц үг, бичвэр оруулах талбар, зураг, PDF,
тоглоомын дүрс, өгүүлбэрийг энэ хувилбар орчуулахгүй. Интернэт, админ эрх шаардахгүй.
Гарын үсэггүй дотоод туршилтын багц. Байгууллагын аюулгүй байдлын тохиргоог бүү өөрчил.

## Developer notes

The host reads UI Automation names on demand, accepts supported controls in the foreground root window,
and shows a temporary non-activating Win32 label. No screenshots, telemetry or input history.
Only exact unambiguous non-contextual labels qualify. Reference and emoji require an explicit domain.
Scrolling in place can leave a label visible until the three-second timeout. Nested popup menus,
privileged apps and controls without UI Automation names may give no result.

Build with stable Rust, Python 3.11+ for packaging only, and the Windows MSVC build tools.

    python scripts/build_pack.py --drafts
    cargo test --locked
    cargo build --locked --release
    python scripts/package_preview.py target/release/rainy-lens.exe

Omitting --drafts requires reviewed entries. To update, close Lens and replace the pack with one
built from the trusted repository. Retain the old folder to roll back. Never load an untrusted pack.
For terminal lookup use cargo run --locked -- dist/lexicon.sqlite3 File on Linux.
The Python scripts and Cargo are not runtime dependencies.

## Release gates

Before distribution, verify Windows 10/11 on real hardware at 100/150/200% DPI, including hotkey
collisions, password fields, focus changes, scrolling, sleep/lock, multi-monitor placement and clean exit.
Require human-reviewed terminology, dependency and license review, signed builds and verified rollback.
OCR, automatic overlay tracking and the Argos translation worker are outside this preview.
