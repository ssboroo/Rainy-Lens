// Short UI labels take precedence over ambiguous general dictionary entries.
pub fn caption(label: &str) -> Option<&'static str> {
    Some(match label {
        "file" => "Файл",
        "home" => "Нүүр",
        "insert" => "Оруулах",
        "draw" => "Зурах",
        "design" => "Загвар",
        "layout" => "Байрлал",
        "references" => "Эшлэл",
        "mailings" => "Захидал",
        "review" => "Хяналт",
        "view" => "Харах",
        "help" => "Тусламж",
        "share" => "Хуваалцах",
        "auto save" | "autosave" => "Авто хадгалалт",
        "search" => "Хайх",
        "themes" => "Загвар",
        "colors" => "Өнгө",
        "fonts" => "Фонтууд",
        "paragraph spacing" => "Догол мөрийн зай",
        "effects" => "Эффект",
        "set as default" => "Үндсэн болгох",
        "watermark" => "Усан тэмдэг",
        "page color" => "Хуудасны өнгө",
        "page borders" => "Хуудасны хүрээ",
        "page background" => "Хуудасны дэвсгэр",
        "document formatting" => "Баримтын хэлбэр",
        "focus" => "Төвлөрөх",
        "paste" => "Буулгах",
        "cut" => "Хайчлах",
        "copy" => "Хуулах",
        "format painter" => "Формат хуулах",
        "clipboard" => "Санах ой",
        "font" => "Фонт",
        "font size" => "Үсгийн хэмжээ",
        "bold" => "Тод",
        "italic" => "Налуу",
        "underline" => "Доогуур зураас",
        "paragraph" => "Догол мөр",
        "styles" => "Загварууд",
        "editing" => "Засах",
        "find" => "Хайх",
        "replace" => "Солих",
        "select" => "Сонгох",
        "dictate" => "Дуугаар бичих",
        "editor" => "Хянагч",
        "add-ins" => "Нэмэлт",
        "comments" => "Сэтгэгдэл",
        "new comment" => "Сэтгэгдэл нэмэх",
        "track changes" => "Өөрчлөлт хянах",
        "accept" => "Зөвшөөрөх",
        "reject" => "Татгалзах",
        "compare" => "Харьцуулах",
        "protect" => "Хамгаалах",
        "language" => "Хэл",
        "translate" => "Орчуулах",
        "proofing" => "Хянан засах",
        "cover page" => "Нүүр хуудас",
        "blank page" => "Хоосон хуудас",
        "page break" => "Хуудас таслах",
        "pages" => "Хуудас",
        "table" => "Хүснэгт",
        "tables" => "Хүснэгт",
        "slides" => "Слайд",
        "illustrations" => "Зураглал",
        "alignment" => "Тэгшлэлт",
        "number" => "Тоо",
        "cells" => "Нүд",
        "pictures" => "Зураг",
        "shapes" => "Дүрс",
        "icons" => "Тэмдэг",
        "chart" => "График",
        "links" => "Холбоос",
        "link" => "Холбоос",
        "bookmark" => "Хавчуурга",
        "header" => "Хуудасны толгой",
        "footer" => "Хуудасны хөл",
        "page number" => "Хуудасны дугаар",
        "text box" => "Бичвэрийн талбар",
        "equation" => "Тэгшитгэл",
        "symbol" => "Тэмдэгт",
        "margins" => "Захын зай",
        "orientation" => "Чиглэл",
        "size" => "Хэмжээ",
        "columns" => "Багана",
        "breaks" => "Таслалт",
        "indent" => "Догол",
        "spacing" => "Зай",
        "position" => "Байрлал",
        "wrap text" => "Текст ороох",
        "align" => "Зэрэгцүүлэх",
        "group" => "Бүлэглэх",
        "rotate" => "Эргүүлэх",
        "ruler" => "Шугам",
        "gridlines" => "Тор",
        "navigation pane" => "Чиглүүлэгч",
        "zoom" => "Масштаб",
        "one page" => "Нэг хуудас",
        "multiple pages" => "Олон хуудас",
        "page width" => "Хуудасны өргөн",
        "read mode" => "Унших горим",
        "print layout" => "Хэвлэх харагдац",
        "new window" => "Шинэ цонх",
        "split" => "Хуваах",
        "switch windows" => "Цонх солих",
        "window" => "Цонх",
        "tools" => "Хэрэгсэл",
        "format" => "Хэлбэр",
        "edit" => "Засах",
        "open" => "Нээх",
        "save" => "Хадгалах",
        "save as" => "Өөр нэрээр хадгалах",
        "close" => "Хаах",
        "settings" => "Тохиргоо",
        "options" => "Тохиргоо",
        "cancel" => "Цуцлах",
        "apply" => "Хэрэглэх",
        "undo" => "Буцаах",
        "redo" => "Дахин хийх",
        "print" => "Хэвлэх",
        "ok" => "За",
        "delete" => "Устгах",
        "new" => "Шинэ",
        "account" => "Бүртгэл",
        "back" => "Буцах",
        "next" => "Дараах",
        "previous" => "Өмнөх",
        "filter" => "Шүүх",
        "sort" => "Эрэмбэлэх",
        "formulas" => "Томьёо",
        "data" => "Өгөгдөл",
        "animations" => "Хөдөлгөөн",
        "transitions" => "Шилжилт",
        "slide show" => "Үзүүлэн",
        "record" => "Бичих",
        "developer" => "Хөгжүүлэгч",
        "accessibility" => "Хүртээмж",
        "yes" => "Тийм",
        "no" => "Үгүй",
        "more" => "Бусад",
        "export" => "Экспорт",
        "import" => "Импорт",
        "info" => "Мэдээлэл",
        "properties" => "Шинж чанар",
        "refresh" => "Шинэчлэх",
        "rename" => "Нэр солих",
        "download" => "Татах",
        "upload" => "Илгээх",
        "history" => "Түүх",
        "bookmarks" => "Хавчуурга",
        "downloads" => "Татсан файл",
        "extensions" => "Өргөтгөл",
        "new tab" => "Шинэ таб",
        "search here" => "Энд хайх",
        "sign in" => "Нэвтрэх",
        "sign out" => "Гарах",
        "exit" => "Гарах",
        "blank document" => "Хоосон баримт",
        "recent" => "Сүүлийн",
        "name" => "Нэр",
        "pinned" => "Бэхэлсэн",
        "favorites" | "favourite" | "favourites" => "Дуртай",
        "date modified" => "Өөрчилсөн огноо",
        "shared with me" => "Надтай хуваалцсан",
        "templates" => "Загварууд",
        "feedback" => "Санал хүсэлт",
        "save a copy" => "Хуулбар хадгалах",
        "save as adobe pdf" => "Adobe PDF болгон хадгалах",
        "this pc" => "Энэ компьютер",
        "browse" => "Хайж сонгох",
        "add a place" => "Байршил нэмэх",
        "personal" => "Хувийн",
        "suggested" => "Санал болгосон",
        "search for online templates" => "Онлайн загвар хайх",
        "welcome to word" => "Word-д тавтай морил",
        "home tab" => "Нүүр",
        "new document" => "Шинэ баримт",
        "open recent" => "Сүүлийн файлыг нээх",
        "recover unsaved documents" => "Хадгалаагүй баримтыг сэргээх",
        "more templates" => "Бусад загвар",
        "office theme" => "Office загвар",
        "upload center" => "Байршуулах төв",
        "quick access" => "Шуурхай хандалт",
        "protect document" => "Баримт хамгаалах",
        "check for issues" => "Асуудал шалгах",
        "manage document" => "Баримт удирдах",
        "version history" => "Хувилбарын түүх",
        "inspect document" => "Баримт шалгах",
        "always open read-only" => "Үргэлж зөвхөн уншихаар нээх",
        "restrict access" => "Хандалт хязгаарлах",
        "add a digital signature" => "Цахим гарын үсэг нэмэх",
        "mark as final" => "Эцсийн гэж тэмдэглэх",
        "compress pictures" => "Зураг шахах",
        "document properties" => "Баримтын шинж чанар",
        "advanced properties" => "Нарийвчилсан шинж чанар",
        "show all properties" => "Бүх шинж чанарыг харуулах",
        "dates" => "Огноо",
        "related dates" => "Холбоотой огноо",
        "related people" => "Холбоотой хүмүүс",
        "last modified" => "Сүүлд өөрчилсөн",
        "created" => "Үүсгэсэн",
        "last printed" => "Сүүлд хэвлэсэн",
        "print preview" => "Хэвлэхийн өмнөх харагдац",
        "printer" => "Хэвлэгч",
        "copies" => "Хувь",
        "collated" => "Багцалсан",
        "uncollated" => "Багцлаагүй",
        "portrait orientation" | "portrait" => "Босоо",
        "landscape orientation" | "landscape" => "Хэвтээ",
        "normal margins" => "Энгийн захын зай",
        "custom margins" => "Өөрийн захын зай",
        "pages per sheet" => "Нэг цаасан дээрх хуудасны тоо",
        "page setup" => "Хуудасны тохиргоо",
        "system" => "Систем",
        "bluetooth" => "Bluetooth",
        "bluetooth & devices" | "bluetooth and devices" => "Bluetooth ба төхөөрөмж",
        "network & internet" | "network and internet" => "Сүлжээ ба интернет",
        "personalization" => "Хувийн тохиргоо",
        "apps" => "Програмууд",
        "accounts" => "Бүртгэлүүд",
        "time & language" | "time and language" => "Цаг ба хэл",
        "gaming" => "Тоглоом",
        "privacy & security" | "privacy and security" => "Нууцлал ба аюулгүй байдал",
        "windows update" => "Windows шинэчлэлт",
        "about" => "Тухай",
        "display" => "Дэлгэц",
        "sound" => "Дуу",
        "notifications" => "Мэдэгдэл",
        "power" => "Тэжээл",
        "storage" => "Хадгалах зай",
        "multitasking" => "Олон үйлдэл",
        "clipboard history" => "Түр санах ойн түүх",
        "nearby sharing" => "Ойролцоо хуваалцах",
        "troubleshoot" => "Алдаа оношлох",
        "recovery" => "Сэргээх",
        "activation" => "Идэвхжүүлэлт",
        "find my device" => "Төхөөрөмжөө олох",
        "for developers" => "Хөгжүүлэгчдэд",
        "windows security" => "Windows хамгаалалт",
        "virus & threat protection" => "Вирус ба аюулын хамгаалалт",
        "firewall & network protection" => "Галт хана ба сүлжээний хамгаалалт",
        "app & browser control" => "Програм ба хөтчийн хяналт",
        "device security" => "Төхөөрөмжийн аюулгүй байдал",
        "task manager" => "Даалгаврын менежер",
        "file explorer" => "Файл хөтөч",
        "recycle bin" => "Хогийн сав",
        "control panel" => "Удирдлагын самбар",
        "device manager" => "Төхөөрөмжийн менежер",
        "command prompt" => "Тушаалын мөр",
        "windows terminal" => "Windows терминал",
        "notepad" => "Тэмдэглэлийн дэвтэр",
        "paint" => "Paint",
        "snipping tool" => "Дэлгэцийн хайч",
        "calculator" => "Тооны машин",
        "copy path" => "Замыг хуулах",
        "open in new window" => "Шинэ цонхонд нээх",
        "pin to quick access" => "Шуурхай хандалтад бэхлэх",
        "send to" => "Илгээх",
        "select all" => "Бүгдийг сонгох",
        "empty recycle bin" => "Хогийн савыг хоослох",
        "restore" => "Сэргээх",
        "compress" => "Шахах",
        "extract" => "Задлах",
        "extract all" => "Бүгдийг задлах",
        "details" => "Дэлгэрэнгүй",
        "large icons" => "Том дүрс",
        "small icons" => "Жижиг дүрс",
        "list" => "Жагсаалт",
        "content" => "Агуулга",
        "sort by" => "Эрэмбэлэх",
        "group by" => "Бүлэглэх",
        "new folder" => "Шинэ хавтас",
        "new item" => "Шинэ зүйл",
        "easy access" => "Хялбар хандалт",
        "preview pane" => "Урьдчилан харах самбар",
        "file name" => "Файлын нэр",
        "save as type" => "Хадгалах төрөл",
        "recent files" => "Сүүлийн файлууд",
        "all files" => "Бүх файл",
        "desktop" => "Ажлын дэлгэц",
        "documents" => "Баримтууд",
        "music" => "Хөгжим",
        "videos" => "Видео",
        "print to pdf" | "microsoft print to pdf" => "PDF болгон хэвлэх",
        "page range" => "Хуудасны муж",
        "all" => "Бүгд",
        "current page" => "Одоогийн хуудас",
        "selection" => "Сонголт",
        "odd pages" => "Сондгой хуудас",
        "even pages" => "Тэгш хуудас",
        "permissions" => "Хандалтын эрх",
        "security" => "Аюулгүй байдал",
        "sharing" => "Хуваалцах",
        "general" => "Ерөнхий",
        "compatibility" => "Нийцтэй байдал",
        "previous versions" => "Өмнөх хувилбарууд",
        "read-only" | "read only" => "Зөвхөн унших",
        "hidden" => "Нуусан",
        "advanced" => "Нарийвчилсан",
        "attributes" => "Шинж чанарууд",
        "location" => "Байршил",
        "size on disk" => "Диск дээрх хэмжээ",
        "contains" => "Агуулна",
        "modified" => "Өөрчилсөн",
        "accessed" => "Хандсан",
        "apply to all" => "Бүгдэд хэрэглэх",
        "yes to all" => "Бүгдэд тийм",
        "no to all" => "Бүгдэд үгүй",
        "skip" => "Алгасах",
        "ignore" => "Үл хэрэгсэх",
        "continue" => "Үргэлжлүүлэх",
        "finish" => "Дуусгах",
        "retry" => "Дахин оролдох",
        "preferences" => "Тохиргоо",
        "new incognito window" | "new inprivate window" => "Нууц цонх",
        "reopen closed tab" => "Хаасан табыг дахин нээх",
        "zoom in" => "Томруулах",
        "zoom out" => "Жижигрүүлэх",
        "full screen" | "fullscreen" => "Бүтэн дэлгэц",
        "find in page" | "find on page" => "Хуудаснаас хайх",
        "save page as" => "Хуудсыг хадгалах",
        "more tools" => "Бусад хэрэгсэл",
        "developer tools" => "Хөгжүүлэгчийн хэрэгсэл",
        "clear browsing data" => "Хөтчийн өгөгдлийг арилгах",
        "passwords" => "Нууц үг",
        "autofill" => "Автомат бөглөлт",
        "search engine" => "Хайлтын систем",
        "default browser" => "Үндсэн хөтөч",
        "on startup" => "Асаахад",
        "appearance" => "Харагдац",
        "languages" => "Хэлнүүд",
        "reset settings" => "Тохиргоог сэргээх",
        "about chrome" | "about microsoft edge" | "about firefox" => "Хөтчийн тухай",
        "inspect" => "Шалгах",
        "reload" => "Дахин ачаалах",
        "forward" => "Урагш",
        "bookmark this tab" => "Энэ табыг хавчуургад нэмэх",
        "bookmark this page" => "Энэ хуудсыг хавчуургад нэмэх",
        "show bookmarks bar" => "Хавчуургын мөрийг харуулах",
        "import bookmarks" => "Хавчуурга импортлох",
        "export bookmarks" => "Хавчуурга экспортлох",
        "open file" => "Файл нээх",
        "save page" => "Хуудас хадгалах",
        "cast" => "Дамжуулах",
        "reading list" => "Унших жагсаалт",
        "collections" => "Цуглуулга",
        "web capture" => "Вэб зураг авалт",
        "command palette" => "Тушаалын самбар",
        "explorer" => "Хөтөч",
        "source control" => "Эх код удирдлага",
        "run and debug" | "run & debug" => "Ажиллуулах ба оношлох",
        "problems" => "Асуудал",
        "output" => "Гаралт",
        "debug console" => "Оношилгооны консол",
        "terminal" => "Терминал",
        "go to file" => "Файл руу очих",
        "go to symbol" => "Тэмдэгт рүү очих",
        "toggle sidebar" | "toggle primary side bar" => "Хажуугийн самбар",
        "toggle panel" => "Доод самбар",
        "word wrap" => "Мөр шилжүүлэх",
        "minimap" => "Жижиг зураг",
        "format document" => "Баримтыг хэлбэржүүлэх",
        "clone repository" => "Кодын сан хувилах",
        "publish branch" => "Салаа нийтлэх",
        "fetch" => "Татаж авах",
        "pull" => "Татах",
        "push" => "Илгээх",
        "commit" => "Өөрчлөлт бүртгэх",
        "create branch" => "Салаа үүсгэх",
        "merge" => "Нэгтгэх",
        "rebase" => "Дахин суурилуулах",
        "stash" => "Түр хадгалах",
        "discard changes" => "Өөрчлөлтийг хаях",
        "open in vscode" | "open in visual studio code" => "VS Code-оор нээх",
        "layers" => "Давхаргууд",
        "filters" => "Шүүлтүүр",
        "timeline" => "Хугацааны шугам",
        "plugins" => "Нэмэлтүүд",
        "workspace" => "Ажлын орчин",
        "playback" => "Тоглуулах",
        "audio" => "Дуу",
        "video" => "Видео",
        "subtitle" => "Хадмал",
        "playlist" => "Тоглуулах жагсаалт",
        "always on top" => "Үргэлж дээр",
        "mute" => "Дуугүй",
        "unmute" => "Дууг нээх",
        "pause" => "Түр зогсоох",
        "resume" => "Үргэлжлүүлэх",
        "stop" => "Зогсоох",
        "leave" => "Гарах",
        "join" => "Нэгдэх",
        "meeting" => "Уулзалт",
        "participants" => "Оролцогчид",
        "chat" => "Чат",
        "share screen" => "Дэлгэц хуваалцах",
        "raise hand" => "Гар өргөх",
        "microphone" => "Микрофон",
        "camera" => "Камер",
        "invite" => "Урих",
        "channels" => "Сувгууд",
        "direct messages" => "Шууд зурвас",
        "threads" => "Хэлхээс",
        "mentions" => "Дурдалт",
        "unread" => "Уншаагүй",
        "mark as read" => "Уншсан гэж тэмдэглэх",
        "archive" => "Архив",
        "inbox" => "Ирсэн",
        "sent" => "Илгээсэн",
        "drafts" => "Ноорог",
        "junk" | "spam" => "Хог",
        "deleted" => "Устгасан",
        "reply" => "Хариулах",
        "reply all" => "Бүгдэд хариулах",
        "attach" | "attach file" => "Файл хавсаргах",
        "send" => "Илгээх",
        "discard" => "Хаях",
        "flag" => "Тэмдэглэх",
        "rules" => "Дүрэм",
        "calendar" => "Хуанли",
        "contacts" | "people" => "Харилцагчид",
        "tasks" => "Даалгавар",
        "notes" => "Тэмдэглэл",
        "from beginning" => "Эхнээс",
        "from current slide" => "Одоогийн слайдаас",
        "hide slide" => "Слайд нуух",
        "duplicate" => "Хувилах",
        "ungroup" => "Бүлэг задлах",
        "bring to front" => "Урд гаргах",
        "send to back" => "Ард оруулах",
        "crop" => "Тайрах",
        "remove background" => "Дэвсгэр арилгах",
        "screenshot" => "Дэлгэцийн зураг",
        "photo album" => "Зургийн цомог",
        "smartart" => "SmartArt",
        "recommended charts" => "Санал болгосон график",
        "pivot table" => "Нэгтгэсэн хүснэгт",
        "pivot chart" => "Нэгдсэн график",
        "slicer" => "Шүүх самбар",
        "get data" => "Өгөгдөл авах",
        "from text/csv" => "Текст/CSV-ээс",
        "existing connections" => "Одоо байгаа холболт",
        "refresh all" => "Бүгдийг шинэчлэх",
        "queries & connections" => "Асуулга ба холболт",
        "flash fill" => "Автомат загвараар бөглөх",
        "text to columns" => "Бичвэрийг баганад хуваах",
        "remove duplicates" => "Давхардлыг арилгах",
        "data validation" => "Өгөгдөл баталгаажуулах",
        "what-if analysis" => "Хувилбарын шинжилгээ",
        "goal seek" => "Зорилго хайх",
        "solver" => "Шийдэгч",
        "page layout" => "Хуудасны байрлал",
        "function library" => "Функцийн сан",
        "defined names" => "Оноосон нэрс",
        "formula auditing" => "Томьёоны шалгалт",
        "calculation" => "Тооцоолол",
        "create from selection" => "Сонголтоос үүсгэх",
        "insert function" => "Функц оруулах",
        "autosum" | "auto sum" => "Нийлбэр",
        "recently used" => "Сүүлд ашигласан",
        "financial" => "Санхүү",
        "logical" => "Логик",
        "text" => "Бичвэр",
        "date & time" | "date and time" | "date time" => "Огноо ба цаг",
        "lookup & reference" | "lookup and reference" | "lookup reference" => "Хайлт ба лавлагаа",
        "math & trig" | "math and trig" | "math trig" => "Математик",
        "more functions" => "Бусад функц",
        "define name" => "Нэр тодорхойлох",
        "name manager" => "Нэрийн менежер",
        "use in formula" => "Томьёонд ашиглах",
        "show formulas" => "Томьёо харуулах",
        "error checking" => "Алдаа шалгах",
        "evaluate formula" => "Томьёо үнэлэх",
        "watch window" => "Хяналтын цонх",
        "calculation options" => "Тооцооны горим",
        "calculate now" => "Одоо тооцоолох",
        "protect sheet" => "Хуудас хамгаалах",
        "protect workbook" => "Ажлын дэвтэр хамгаалах",
        "allow edit ranges" => "Засварлах мужийг зөвшөөрөх",
        "trace precedents" => "Нөлөөлөх нүднүүд",
        "trace dependents" => "Хамаарах нүднүүд",
        "remove arrows" => "Сумыг арилгах",
        "layer mask" => "Давхаргын маск",
        "blending mode" => "Холих горим",
        "adjustments" => "Тохируулга",
        "brush tool" => "Бийр",
        "pen tool" => "Үзэг",
        "lasso tool" => "Гогцоо",
        "clone stamp" => "Хувилагч тамга",
        "healing brush" => "Засварын бийр",
        "crop tool" => "Тайрах хэрэгсэл",
        "free transform" => "Чөлөөт хувиргалт",
        "artboards" => "Зургийн самбар",
        "swatches" => "Өнгөний дээж",
        "paths" => "Замууд",
        "smart object" => "Ухаалаг объект",
        "render queue" => "Рендерийн дараалал",
        "composition" => "Найруулга",
        "effects & presets" | "effects and presets" => "Эффект ба тохиргоо",
        "color grading" => "Өнгө засалт",
        "keyframes" | "keyframe" => "Түлхүүр кадр",
        "object mode" => "Объектын горим",
        "edit mode" => "Засварын горим",
        "sculpt mode" => "Баримлын горим",
        "geometry nodes" => "Геометрийн зангилаа",
        "modifiers" => "Өөрчлөгч",
        "outliner" => "Тоймлогч",
        "uv editing" => "UV засвар",
        "video sequencer" => "Видео дараалуур",
        "dope sheet" => "Үйлдлийн хуудас",
        "graph editor" => "График засварлагч",
        "extrude" => "Сунгах",
        "revolve" => "Эргүүлэх",
        "loft" => "Холбож үүсгэх",
        "sweep" => "Шүүрдэх",
        "fillet" => "Дугуйруулах",
        "chamfer" => "Налуулах",
        "boolean" => "Буль",
        "hatch" => "Штрихлэл",
        "dimension" => "Хэмжээс",
        "constraints" => "Хязгаарлалт",
        "sketch" => "Ноорог",
        "assembly" => "Угсралт",
        "viewport" => "Харагдацын цонх",
        "scenes" => "Үзэгдэл",
        "sources" => "Эх үүсвэр",
        "audio mixer" => "Дууны холигч",
        "start streaming" => "Дамжуулалт эхлүүлэх",
        "start recording" => "Бичлэг эхлүүлэх",
        "studio mode" => "Студийн горим",
        "containers" => "Контейнер",
        "images" => "Дүрс",
        "volumes" => "Боть",
        "environments" => "Орчин",
        "headers" => "Толгой",
        "params" => "Параметр",
        "response" => "Хариу",
        "add to archive" => "Архивт нэмэх",
        "test archive" => "Архив шалгах",
        "quick scan" => "Шуурхай шалгалт",
        "full scan" => "Бүрэн шалгалт",
        "custom scan" => "Өөрийн шалгалт",
        "quarantine" => "Тусгаарлалт",
        "real-time protection" => "Бодит цагийн хамгаалалт",
        "threat history" => "Аюулын түүх",
        "exclusions" => "Хасалт",
        "new chat" => "Шинэ чат",
        "system prompt" => "Системийн заавар",
        "load model" => "Загвар ачаалах",
        "unload model" => "Загвар буулгах",
        "local server" => "Дотоод сервер",
        "regenerate" => "Дахин үүсгэх",
        "deafen" => "Сонсохгүй",
        "screen share" => "Дэлгэц хуваалцах",
        "unattended access" => "Хяналтгүй хандалт",
        "share link" => "Холбоос хуваалцах",
        "offline access" => "Офлайн хандалт",
        _ => return extra_caption(label),
    })
}
fn extra_caption(label: &str) -> Option<&'static str> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static UI: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    UI.get_or_init(|| {
        include_str!("ui-mn.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    })
    .get(label)
    .copied()
}

pub fn composed(label: &str) -> Option<String> {
    for delimiter in [" / ", " | ", " - ", " & ", " and ", " + ", ": "] {
        if let Some((left, right)) = label.split_once(delimiter) {
            let a = caption(left)?;
            let b = caption(right)?;
            let join = match delimiter {
                " and " | " & " => " ба ",
                other => other,
            };
            return Some(format!("{a}{join}{b}"));
        }
    }
    numbered(label)
}

fn numbered(label: &str) -> Option<String> {
    let (base, suffix) = label.rsplit_once(' ')?;
    let digits = suffix.trim_start_matches('(').trim_end_matches(')');
    if digits.is_empty() || digits.len() > 8 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if suffix != digits && suffix != format!("({digits})") {
        return None;
    }
    caption(base).map(|text| format!("{text} {suffix}"))
}

pub const LANG: [(&str, &str, &str); 5] = [
    ("EN", "English", "en-US"),
    ("RU", "Орос", "ru-RU"),
    ("ZH", "Хятад", "zh-CN"),
    ("JA", "Япон", "ja-JP"),
    ("KO", "Солонгос", "ko-KR"),
];
fn shortcut_token(token: &str) -> bool {
    let t = token.trim();
    if t.is_empty() {
        return false;
    }
    let upper = t.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "DEL"
            | "DELETE"
            | "INS"
            | "INSERT"
            | "ESC"
            | "ESCAPE"
            | "TAB"
            | "ENTER"
            | "SPACE"
            | "HOME"
            | "END"
            | "PGUP"
            | "PGDN"
            | "BKSP"
            | "BACKSPACE"
    ) {
        return true;
    }
    if upper.len() >= 2
        && upper.starts_with('F')
        && upper[1..].chars().all(|c| c.is_ascii_digit())
        && upper[1..]
            .parse::<u8>()
            .is_ok_and(|n| (1..=24).contains(&n))
    {
        return true;
    }
    let Some((modifiers, key)) = upper.rsplit_once('+') else {
        return false;
    };
    modifiers.split('+').all(|part| {
        matches!(
            part,
            "CTRL" | "CONTROL" | "ALT" | "SHIFT" | "WIN" | "CMD" | "COMMAND" | "META" | "OPTION"
        )
    }) && (key.len() == 1 || shortcut_token(key))
}

fn strip_menu_marks(value: &str) -> String {
    value
        .trim()
        .trim_end_matches(['>', '›', '»', '▸', '►', '▶', '▼', '▽', '˅', '⌄'])
        .trim_start_matches(['•', '·', '●'])
        .trim()
        .to_owned()
}

fn strip_shortcut_suffix(value: &str) -> String {
    let mut parts: Vec<&str> = value.split_whitespace().collect();
    while parts.len() > 1 {
        let last = parts[parts.len() - 1];
        let mut consumed = 0;
        // A bare Tab, Home, Space or End can be part of the actual command.
        // Strip only an explicit chord, function key or parenthesized hint.
        for n in (1..=9.min(parts.len() - 1)).rev() {
            let tail = &parts[parts.len() - n..];
            if !tail
                .windows(2)
                .all(|w| w[0].ends_with('+') || w[1].starts_with('+'))
            {
                continue;
            }
            let joined = tail.concat();
            let hint = joined.strip_prefix('(').and_then(|s| s.strip_suffix(')'));
            let key = hint.unwrap_or(&joined);
            if (hint.is_some() || key.contains('+') || key.starts_with(['F', 'f']))
                && shortcut_token(key)
            {
                consumed = n;
                break;
            }
        }
        if consumed == 0 {
            if last.len() == 1 && parts.len() > 2 {
                let chord = format!("{}+{}", parts[parts.len() - 2], last);
                if shortcut_token(&chord) {
                    parts.truncate(parts.len() - 2);
                    continue;
                }
            }
            break;
        }
        parts.truncate(parts.len() - consumed);
    }
    parts.join(" ")
}

pub fn normalize_label(label: &str) -> String {
    let raw = label.split('\t').next().unwrap_or(label).trim();
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '&' if chars.peek() == Some(&'&') => {
                chars.next();
                out.push('&');
            }
            '&' if chars.peek().is_some_and(|c| c.is_alphanumeric()) => {}
            '\u{00ad}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{feff}' => {}
            '’' | '‘' => out.push('\''),
            '‐' | '‑' | '–' => out.push('-'),
            '：' => out.push(':'),
            _ => out.push(ch),
        }
    }
    let marks = strip_menu_marks(&out);
    let cleaned = strip_shortcut_suffix(&marks);
    let value = cleaned.trim_end_matches([
        '.', '…', ':', '⋯', '。', '．', '>', '›', '»', '▸', '►', '▶', ' ',
    ]);
    // Windows localized accelerators such as "保存(&S)" now end in "(S)".
    let mut text = value;
    if raw.contains("(&") && value.ends_with(')') {
        if let Some((base, suffix)) = value.rsplit_once('(') {
            if suffix.len() == 2 && suffix.as_bytes()[0].is_ascii_alphanumeric() {
                text = base.trim_end_matches(['.', '…', ' ', ':']);
            }
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn user_content(label: &str) -> bool {
    let s = label.trim();
    if s.is_empty() {
        return true;
    }
    let lower = s.to_ascii_lowercase();
    const EXTS: &[&str] = &[
        ".docx", ".doc", ".docm", ".dotx", ".pdf", ".xlsx", ".xls", ".pptx", ".ppt", ".txt",
        ".rtf", ".odt", ".csv", ".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".md", ".rs",
        ".py", ".js", ".ts", ".tsx", ".jsx", ".html", ".htm", ".json", ".xml", ".yml", ".yaml",
        ".toml", ".zip", ".7z", ".rar", ".exe", ".msi", ".dll", ".iso",
    ];
    if EXTS
        .iter()
        .any(|ext| lower.ends_with(ext) || lower.contains(&format!("{ext} ")))
    {
        return true;
    }
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("www.")
    {
        return true;
    }
    if s.contains('/') {
        let key = normalize_label(&lower);
        if caption(&key).is_some() || key.contains(" / ") && composed(&key).is_some() {
            return false;
        }
    }
    if s.contains('\\') || s.contains('/') && s.len() > 3 {
        return true;
    }
    if s.contains('@') && s.contains('.') {
        return true;
    }
    false
}
pub fn detect(label: &str) -> usize {
    let mut counts = [0usize; 5];
    for ch in label.chars() {
        let code = ch as u32;
        if (0xAC00..=0xD7AF).contains(&code) || (0x1100..=0x11FF).contains(&code) {
            counts[4] += 1;
        } else if (0x3040..=0x30FF).contains(&code) {
            counts[3] += 1;
        } else if (0x4E00..=0x9FFF).contains(&code) {
            counts[2] += 1;
        } else if (0x0400..=0x04FF).contains(&code) {
            counts[1] += 1;
        } else if ch.is_ascii_alphabetic() {
            counts[0] += 1;
        }
    }
    counts
        .iter()
        .enumerate()
        .max_by_key(|(_, n)| *n)
        .filter(|(_, n)| **n > 0)
        .map(|(i, _)| i)
        .unwrap_or(0)
}
pub fn resolve(label: &str, preferred: usize) -> Option<String> {
    if preferred == 0 {
        let detected = detect(label);
        if detected != 0 {
            return english(label, detected);
        }
    }
    english(label, preferred).or_else(|| english(label, detect(label)))
}
pub fn english(label: &str, lang: usize) -> Option<String> {
    let s = normalize_label(label).to_lowercase();
    if s.is_empty() {
        return None;
    }
    if lang == 0 {
        return Some(s);
    }
    const MAP: &str = "file|файл|文件|ファイル|파일
home|главная|开始|ホーム|홈
insert|вставка|插入|挿入|삽입
draw|рисование|绘图|描画|그리기
design|конструктор|设计|デザイン|디자인
layout|макет|布局|レイアウト|레이아웃
references|ссылки|引用|参考資料|참조
mailings|рассылки|邮件|差し込み文書|편지
review|рецензирование|审阅|校閲|검토
view|вид|视图|表示|보기
help|справка|帮助|ヘルプ|도움말
share|поделиться|共享|共有|공유
open|открыть|打开|開く|열기
save|сохранить|保存|保存|저장
save as|сохранить как|另存为|名前を付けて保存|다른 이름으로 저장
close|закрыть|关闭|閉じる|닫기
settings|настройки|设置|設定|설정
edit|правка|编辑|編集|편집
tools|инструменты|工具|ツール|도구
window|окно|窗口|ウィンドウ|창
format|формат|格式|書式|서식
search|поиск|搜索|検索|검색
find|найти|查找|検索|찾기
replace|заменить|替换|置換|바꾸기
copy|копировать|复制|コピー|복사
cut|вырезать|剪切|切り取り|잘라내기
paste|вставить|粘贴|貼り付け|붙여넣기
delete|удалить|删除|削除|삭제
undo|отменить|撤销|元に戻す|실행 취소
redo|повторить|重做|やり直し|다시 실행
print|печать|打印|印刷|인쇄
cancel|отмена|取消|キャンセル|취소
apply|применить|应用|適用|적용
yes|да|是|はい|예
no|нет|否|いいえ|아니요
ok|ок|确定|ok|확인
back|назад|返回|戻る|뒤로
next|далее|下一步|次へ|다음
exit|выход|退出|終了|종료
new|создать|新建|新規|새로 만들기
font|шрифт|字体|フォント|글꼴
colors|цвета|颜色|配色|색
themes|темы|主题|テーマ|테마
effects|эффекты|效果|効果|효과
table|таблица|表格|表|표
pictures|рисунки|图片|画像|그림
language|язык|语言|言語|언어
data|данные|数据|データ|데이터
account|учетная запись|帐户|アカウント|계정
refresh|обновить|刷新|更新|새로 고침
downloads|загрузки|下载|ダウンロード|다운로드
options|параметры|选项|オプション|옵션
preferences|настройки|偏好设置|環境設定|환경 설정
properties|свойства|属性|プロパティ|속성
about|о программе|关于|バージョン情報|정보
select all|выделить все|全选|すべて選択|모두 선택
find|найти|查找|検索|찾기
replace|заменить|替换|置換|바꾸기
zoom|масштаб|缩放|ズーム|확대/축소
full screen|полный экран|全屏|全画面|전체 화면
print preview|предварительный просмотр|打印预览|印刷プレビュー|인쇄 미리 보기
page setup|параметры страницы|页面设置|ページ設定|페이지 설정
recent|недавние|最近|最近使った項目|최근
favorites|избранное|收藏夹|お気に入り|즐겨찾기
history|журнал|历史记录|履歴|기록
bookmarks|закладки|书签|ブックマーク|북마크
extensions|расширения|扩展|拡張機能|확장 프로그램
new tab|новая вкладка|新标签页|新しいタブ|새 탭
new window|новое окно|新窗口|新しいウィンドウ|새 창
reload|обновить|重新加载|再読み込み|새로고침
forward|вперед|前进|進む|앞으로
developer tools|инструменты разработчика|开发者工具|デベロッパー ツール|개발자 도구
inspect|проверить|检查|検証|검사
clear browsing data|очистить данные браузера|清除浏览数据|閲覧データを削除|인터넷 사용 기록 삭제
task manager|диспетчер задач|任务管理器|タスク マネージャー|작업 관리자
file explorer|проводник|文件资源管理器|エクスプローラー|파일 탐색기
control panel|панель управления|控制面板|コントロール パネル|제어판
recycle bin|корзина|回收站|ごみ箱|휴지통
this pc|этот компьютер|此电脑|PC|내 PC
documents|документы|文档|ドキュメント|문서
pictures|изображения|图片|画像|사진
music|музыка|音乐|ミュージック|음악
videos|видео|视频|ビデオ|동영상
desktop|рабочий стол|桌面|デスクトップ|바탕 화면
network|сеть|网络|ネットワーク|네트워크
display|дисплей|显示|ディスプレイ|디스플레이
sound|звук|声音|サウンド|소리
privacy|конфиденциальность|隐私|プライバシー|개인 정보
security|безопасность|安全|セキュリティ|보안
update|обновление|更新|更新|업데이트
install|установить|安装|インストール|설치
uninstall|удалить|卸载|アンインストール|제거
rename|переименовать|重命名|名前の変更|이름 바꾸기
properties|свойства|属性|プロパティ|속성
delete|удалить|删除|削除|삭제
copy|копировать|复制|コピー|복사
paste|вставить|粘贴|貼り付け|붙여넣기
cut|вырезать|剪切|切り取り|잘라내기
undo|отменить|撤销|元に戻す|실행 취소
redo|повторить|重做|やり直し|다시 실행
filter|фильтр|筛选|フィルター|필터
sort|сортировка|排序|並べ替え|정렬
group|группировать|组合|グループ化|그룹
ungroup|разгруппировать|取消组合|グループ解除|그룹 해제
align|выровнять|对齐|配置|맞춤
rotate|повернуть|旋转|回転|회전
crop|обрезать|裁剪|トリミング|자르기
layers|слои|图层|レイヤー|레이어
filters|фильтры|滤镜|フィルター|필터
timeline|шкала времени|时间轴|タイムライン|타임라인
export|экспорт|导出|エクスポート|내보내기
import|импорт|导入|インポート|가져오기
play|воспроизвести|播放|再生|재생
pause|пауза|暂停|一時停止|일시 중지
stop|стоп|停止|停止|중지
record|запись|录制|録音|녹화
mute|без звука|静音|ミュート|음소거
fullscreen|полный экран|全屏|全画面|전체 화면
reply|ответить|回复|返信|회신
reply all|ответить всем|全部回复|全員に返信|전체 회신
forward|переслать|转发|転送|전달
send|отправить|发送|送信|보내기
inbox|входящие|收件箱|受信トレイ|받은 편지함
drafts|черновики|草稿|下書き|임시 보관함
calendar|календарь|日历|予定表|일정
contacts|контакты|联系人|連絡先|연락처
chat|чат|聊天|チャット|채팅
meeting|собрание|会议|会議|모임
participants|участники|参与者|参加者|참가자
share screen|демонстрация экрана|共享屏幕|画面共有|화면 공유
leave|покинуть|离开|退出|나가기
join|присоединиться|加入|参加|참가
commit|зафиксировать|提交|コミット|커밋
branch|ветка|分支|ブランチ|브랜치
push|отправить|推送|プッシュ|푸시
pull|получить|拉取|プル|풀
clone|клонировать|克隆|クローン|복제
terminal|терминал|终端|ターミナル|터미널
debug|отладка|调试|デバッグ|디버그
run|запустить|运行|実行|실행
build|сборка|生成|ビルド|빌드
problems|проблемы|问题|問題|문제
output|выходные данные|输出|出力|출력
explorer|проводник|资源管理器|エクスプローラー|탐색기
source control|система управления версиями|源代码管理|ソース管理|소스 제어
extensions|расширения|扩展|拡張機能|확장";
    MAP.lines()
        .find(|line| line.split('|').nth(lang) == Some(s.as_str()))
        .map(|line| line.split('|').next().unwrap().to_owned())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extra_ui_coverage() {
        let mut keys = std::collections::HashSet::new();
        for row in include_str!("ui-mn.tsv").lines() {
            let (key, mn) = row.split_once('\t').unwrap();
            assert!(keys.insert(key));
            assert_eq!(normalize_label(key), key);
            assert_eq!(caption(key), Some(mn));
            assert!(!mn.is_empty());
        }
        assert_eq!(numbered("layer 12").as_deref(), Some("Давхарга 12"));
        assert!(numbered("layer 12.jpg").is_none());
        assert!(!user_content("Play/Pause"));
        assert_eq!(normalize_label("New Tab Ctrl+T"), "New Tab");
        assert!(composed("file and edit").is_some());
        assert!(composed("file and xxxunknown").is_none());
        assert!(user_content("private/report.pdf"));
        assert!(user_content("folder/data"));
    }

    #[test]
    fn ui_marks_preserve_words() {
        for (raw, expected) in [
            ("&File...", "File"),
            ("Save As… (Ctrl + Shift + S)", "Save As"),
            ("Bluetooth & Devices", "Bluetooth & Devices"),
            ("Bookmarks && Lists", "Bookmarks & Lists"),
            ("Color Space", "Color Space"),
            ("Bookmark This Tab Ctrl+D", "Bookmark This Tab"),
            ("Go Home", "Go Home"),
            ("New Window (&W)...", "New Window"),
            ("保存(&S)", "保存"),
            ("Don’t\u{200b} Save", "Don't Save"),
            ("Re‑open", "Re-open"),
            ("Refresh F5", "Refresh"),
            ("A + B", "A + B"),
        ] {
            assert_eq!(normalize_label(raw), expected, "{raw}");
            assert_eq!(normalize_label(expected), expected);
        }
    }

    #[test]
    fn languages() {
        for (i, s) in ["Home", "Главная", "开始", "ホーム", "홈"]
            .iter()
            .enumerate()
        {
            assert_eq!(english(s, i).as_deref(), Some("home"));
        }
        assert_eq!(english("Share", 1), None);
        assert_eq!(detect("Главная"), 1);
        assert_eq!(detect("开始"), 2);
        assert_eq!(detect("ホーム"), 3);
        assert_eq!(detect("홈"), 4);
        assert_eq!(resolve("Главная", 0).as_deref(), Some("home"));
        assert_eq!(resolve("Home", 1).as_deref(), Some("home"));
        assert_eq!(normalize_label("&File..."), "File");
        assert_eq!(normalize_label("More..."), "More");
        assert_eq!(normalize_label("More…"), "More");
        assert_eq!(normalize_label("More . . ."), "More");
        assert_eq!(normalize_label("Save && Exit:"), "Save & Exit");
        assert_eq!(normalize_label("Save Ctrl+S"), "Save");
        assert_eq!(normalize_label("Open... ▶"), "Open");
        assert_eq!(normalize_label("Print	Ctrl+P"), "Print");
        assert_eq!(
            normalize_label("https://rainy.studio"),
            "https://rainy.studio"
        );
        assert_eq!(english("&Home\tCtrl+H", 0).as_deref(), Some("home"));
        assert_eq!(english("Save Ctrl+S", 0).as_deref(), Some("save"));
        assert_eq!(resolve("More...", 0).as_deref(), Some("more"));
        assert_eq!(english("Файл", 1).as_deref(), Some("file"));
        assert_eq!(english("Файл хөтөч", 1), None);
        assert_eq!(english("Проводник", 1).as_deref(), Some("file explorer"));
        assert_eq!(
            english("文件资源管理器", 2).as_deref(),
            Some("file explorer")
        );
        assert_eq!(caption("pinned"), Some("Бэхэлсэн"));
        assert_eq!(caption("blank document"), Some("Хоосон баримт"));
        assert_eq!(caption("recent"), Some("Сүүлийн"));
        assert_eq!(caption("name"), Some("Нэр"));
        assert_eq!(caption("more"), Some("Бусад"));
        assert!(user_content("Receipt-2133-2411.docx"));
        assert!(user_content("Эм.docx"));
        assert!(user_content("https://example.com/app"));
        assert!(user_content("notes.md"));
        assert!(!user_content("Blank document"));
        assert!(!user_content("Recent"));
        assert!(!user_content("File Explorer"));
        assert_eq!(caption("windows update"), Some("Windows шинэчлэлт"));
        assert_eq!(
            caption("bluetooth & devices"),
            Some("Bluetooth ба төхөөрөмж")
        );
        assert_eq!(caption("developer tools"), Some("Хөгжүүлэгчийн хэрэгсэл"));
        assert_eq!(caption("command palette"), Some("Тушаалын самбар"));
        assert_eq!(caption("share screen"), Some("Дэлгэц хуваалцах"));
        assert_eq!(caption("object mode"), Some("Объектын горим"));
        assert_eq!(caption("render queue"), Some("Рендерийн дараалал"));
        assert_eq!(caption("start streaming"), Some("Дамжуулалт эхлүүлэх"));
        assert_eq!(caption("quick scan"), Some("Шуурхай шалгалт"));
        assert_eq!(caption("new chat"), Some("Шинэ чат"));
        assert_eq!(caption("geometry nodes"), Some("Геометрийн зангилаа"));
    }
    #[test]
    fn word_ribbon() {
        for text in "File|Home|Insert|Draw|Design|Layout|References|Mailings|Review|View|Help|Share|Themes|Colors|Fonts|Effects|Set as Default|Paragraph Spacing|Watermark|Page Color|Page Borders|Document Formatting|Page Background".split('|'){assert!(caption(&text.to_ascii_lowercase()).is_some())}
        assert_eq!(caption("file"), Some("Файл"));
        assert_eq!(caption("clipboard"), Some("Санах ой"));
        assert_eq!(caption("font"), Some("Фонт"));
        assert_eq!(caption("paragraph"), Some("Догол мөр"));
        assert_eq!(caption("styles"), Some("Загварууд"));
        assert_eq!(caption("editing"), Some("Засах"));
        assert_eq!(caption("undo"), Some("Буцаах"));
        assert_eq!(caption("slides"), Some("Слайд"));
        assert_eq!(caption("tables"), Some("Хүснэгт"));
        assert_eq!(caption("illustrations"), Some("Зураглал"));
        assert_eq!(caption("alignment"), Some("Тэгшлэлт"));
        assert_eq!(caption("number"), Some("Тоо"));
        assert_eq!(caption("cells"), Some("Нүд"));
        assert_eq!(caption("share"), Some("Хуваалцах"));
        assert_eq!(caption("my document"), None);
        for text in "Blank document|Recent|Name|More|Pinned|Date modified|Shared with me|Templates|Account|Feedback|Options|Save a Copy"
            .split('|')
        {
            assert!(caption(&text.to_ascii_lowercase()).is_some(), "{text}");
        }
    }
}
