# RAINY LENS 0.3 Beta · Windows 10/11 x64

Туршилтын гарын үсэгтэй хувилбар. Windows нийтлэгчийг танихгүй байж болно.
Байгууллагын хамгаалалт, сертификатын итгэмжлэлийн тохиргоог өөрчлөх шаардлагагүй.

1. Rainy-Lens-Beta-Setup.exe нээнэ. Ашиглаж байсан Lens-ээ эхлээд Ctrl + Alt + Q дарж хаана.
2. Өгүүлбэр орчуулах бол Download EN-MN AI сонгоод таталтыг зөвшөөрнө. Эхний удаа
   ойролцоогоор 170 MiB татна. Дараа нь офлайнаар ажиллана. Таталт тасарвал
   Start > Rainy Lens Beta > Install or check AI хэсгээс давтан ажиллуулна.
3. Дүрс дээрх бичвэр уншихад Windows English (US) OCR хэлний багц шаардлагатай.
   AI ажиллахгүй бол Microsoft Visual C++ Redistributable x64 суусан эсэхийг шалгана.
4. Том асаах товч дарна. Эхлэх үед орчуулга унтраалттай байна.
5. Англи үг дээр хулганаа тогтооно.

Auto — заагч тогтоход орчуулж, зургаан секунд тутам дахин шалгана.
Hover — заагчийн байрлал өөрчлөгдөх бүрд нэг удаа орчуулна.
Region — дэлгэц дээр хүрээ чирж сонгоно. Баруун товчоор цуцална.
Хүрээн дотор заагч байрлах үед орчуулна. OCR нь заагчийн ойр орчмыг унших тул
сонгосон хүрээний гаднах бичвэрийг ч унших боломжтой.

Хөвөгч самбарыг зүүн хэсгээс чирнэ. Цэг дээр дарж асааж, унтраана.
Самбарын араан дээр дарж үндсэн цонхыг нээж, нууна.
Үндсэн цонхны араа эсвэл хулганы баруун товчоор цэс нээнэ.
AI багцгүй үед AI Translation унтраалттай байна. Суулгасны дараа асаана.

Ctrl + Alt + J   Товч, цэс, заасан мөрийг орчуулах
Ctrl + Alt + K   Зураг дээр заасан мөрийг OCR-оор уншиж орчуулах
Ctrl + Alt + A   Заагч тогтоход автоматаар орчуулах горим асаах / унтраах
Ctrl + Alt + Q   Гарах

Автомат горим эхлэхдээ унтраалттай. Идэвхтэй цонхны заагч орчмын 1000 × 136 хүртэл
пикселийг санах ойд уншина. Нууц мэдээлэлтэй цонхон дээр бүү ашиглаарай.
Танигдсан нууц үг, засварлах талбарыг алгасдаг ч зурагт байгаа нууц өгөгдлийг
найдвартай ялгахгүй. Орчуулга болон дэлгэцийн зургийг файлд бичихгүй.
Хулганаа хөдөлгөхөд тайлбар арилна. Хөдөлгөөнгүй гүйлгэсэн үед хуучин тайлбар
5 секунд харагдаж болно. Бүх дэлгэцийг зэрэг орчуулахгүй. Толь, AI хариуг нягтална уу.

Устгахдаа Ctrl + Alt + Q дарж Windows Settings > Apps хэсгээс Rainy Lens 0.3 Beta-г сонгоно.
Задалсан туршилтын ZIP-д install файлыг ажиллуулна. Суулгасан хавтсыг гараар зөөхгүй.

## Build and verification

Rust stable and Windows x64. Build the dictionary with python scripts/build_pack.py --drafts,
run cargo test --locked, cargo build --release --locked, then run
python beta/stage.py target/release/rainy-lens.exe and makensis beta/setup.nsi.
Stage uses the official embeddable CPython archive with pinned digest. The app is native Rust.
Optional inference uses its own local Python runtime and CTranslate2 CPU worker. No system Python
is needed. Do not distribute as a trusted commercial build without licensing and Windows QA.
Test against Windows 10/11 at multiple DPI settings, dialogs, lock, app changes and clean uninstall.
Use the English OCR pack. Protected surfaces, elevated windows, games and PDF viewers can fail.

## Optional model

https://huggingface.co/Tsengel-mn/argos-mongolian
Tsengel-mn English to Mongolian FP16, GPL-3.0 per publisher, revision in assets.json.
https://www.gnu.org/licenses/gpl-3.0.html
Weights and wheels download on explicit consent from Hugging Face and PyPI. Verify commercial
deployment and training data rights separately. The beta installer does not embed model weights.
