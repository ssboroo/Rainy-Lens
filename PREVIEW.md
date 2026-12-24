# RAINY LENS 0.4 Beta
RAINY STUDIO
business@rainy.studio
90220101

## Суулгах

Windows 10/11 Intel ба AMD компьютерт зориулав. ZIP задалж Rainy-Lens-Beta-Setup.exe нээнэ.
Суулгагч 32 эсвэл 64 битийн үндсэн программыг сонгоно. Өмнөх Rainy Lens ажиллаж байвал
Ctrl + Alt + Q дарж хаана. Үндсэн тольд интернэт, тусдаа Python, .NET, админ эрх шаардахгүй.
Туршилтын сертификаттай. Windows нийтлэгчийг баталгаажуулж чадахгүй байж болно.
Байгууллагын аюулгүй байдлын хоригийг бүү өөрчил.

## Эхлэх

1. Хэлний нэрийг дарж эх хэлээ сонгоно. Англи хэл хамгийн өргөн сантай.
   Орос, хятад, япон, солонгос хэлэнд түгээмэл цэсний хязгаарлагдмал толь ажиллана.
2. Auto-г сонгоод том асаах товчийг дарна. Том цонх нуугдаж хөвөгч самбар үлдэнэ.
3. Word зэрэг орчуулах цонхоо идэвхжүүлнэ. Хулганаа үг дээр тогтоох шаардлагагүй.
4. Жижиг самбарын цэгээр түр зогсооно. Араагаар үндсэн цонхыг нээнэ.
   Самбарын зүүн талаас чирж байрлуулна. Хэлний код дээр дарж хэл солино.
5. Том цонхны араа эсвэл жижиг самбарын баруун товчоор тохиргоо нээж AI, OCR,
   хэл, Програмын тухай хэсгийг сонгоно. Ctrl + Alt + Q дарж гарна.

Auto — идэвхтэй цонхны танигдсан удирдлагыг монгол бичвэрээр давхарлаж харуулна.
Эх программын тохиргоо, файл, баримтыг өөрчлөхгүй. Гарын товчлол Ctrl + Alt + A.
Таб шинэчлэгдэхгүй бол Ctrl + Alt + J дарж дахин уншуулна. Давхардсан эсвэл
зай хүрэхгүй бичвэр, тусгай дүрслэлтэй цэс, бүх баримт бүрэн орчуулагдахгүй.
Автоматаар бүтэн дэлгэцийг тасралтгүй уншихгүй. Office дээр OCR асаалттай бол
цонхны дээд хэсгээс цэсний танил нэрийг нэмж танина. Зураг, текстийг түүх болгон хадгалахгүй.
Нууц мэдээлэлтэй дэлгэц дээр OCR-ийг унтраана уу.

Hover — заасан удирдлага эсвэл мөр. Ctrl + Alt + J орчуулах, Ctrl + Alt + K OCR.
Region — чирж хүрээ сонгоно. Хүрээн доторх заагчийн ойр орчмын мөрийг уншина.
Энэ хоёр горимд англи өгүүлбэрийн орчуулгад нэмэлт AI багц ашиглаж болно.
AI загвар болон толь алдаа гаргаж болзошгүй.

## Нэмэлт боломж

OCR-д тухайн хэлний Windows OCR багц хэрэгтэй. AI бол 64 битийн нэмэлт.
Start > Rainy Lens Beta > Install or check AI. Эхний удаа интернэтээр 175 MB орчим татна.
Зарим машинд Microsoft Visual C++ x64 runtime хэрэгтэй. Татаж дуусгаад тохиргооноос AI-г асаана.
Устгахдаа программаа хааж Settings > Apps > Rainy Lens 0.4 Beta-г сонгоно.

## Developer notes

Build stable Rust for i686 and x86_64. Run python scripts/build_pack.py --drafts,
then python beta/stage.py EXE64 PYTHON_EMBED_ZIP EXE32 and makensis beta/setup.nsi.
The optional local worker uses the Tsengel-mn FP16 English to Mongolian model
https://huggingface.co/Tsengel-mn/argos-mongolian (GPL-3.0 per publisher)
https://www.gnu.org/licenses/gpl-3.0.html
Weights and wheels download separately. See assets.json for digests and revision.
Verify terminology, licensing, Windows DPI, screen readers, foreground changes,
resource usage, signing and rollback before any production deployment.
