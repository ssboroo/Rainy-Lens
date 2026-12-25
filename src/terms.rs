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
        "mailings" => "Илгээмж",
        "review" => "Хяналт",
        "view" => "Харах",
        "help" => "Тусламж",
        "share" => "Хуваалцах",
        "auto save" | "autosave" => "Авто хадгалалт",
        "search" => "Хайх",
        "themes" => "Загвар",
        "colors" => "Өнгө",
        "fonts" => "Үсэг",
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
        "clipboard" => "Түр сан",
        "font" => "Фонт",
        "font size" => "Үсгийн хэмжээ",
        "bold" => "Тод",
        "italic" => "Налуу",
        "underline" => "Доогуур зураас",
        "paragraph" => "Догол мөр",
        "styles" => "Загварууд",
        "editing" => "Засвар",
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
        "tables" => "Хүснэгтүүд",
        "pictures" => "Зураг",
        "shapes" => "Дүрс",
        "icons" => "Тэмдэг",
        "chart" => "График",
        "links" => "Холбоос",
        "link" => "Холбоос",
        "bookmark" => "Хавчуурга",
        "header" => "Толгой",
        "footer" => "Хөл",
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
        "save as" => "Нэр өгч хадгалах",
        "close" => "Хаах",
        "settings" => "Тохиргоо",
        "options" => "Сонголт",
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
        _ => return None,
    })
}
pub const LANG: [(&str, &str, &str); 5] = [
    ("EN", "English", "en-US"),
    ("RU", "Орос", "ru-RU"),
    ("ZH", "Хятад", "zh-CN"),
    ("JA", "Япон", "ja-JP"),
    ("KO", "Солонгос", "ko-KR"),
];
pub fn normalize_label(label: &str) -> String {
    let raw = label.split('\t').next().unwrap_or(label).trim();
    let mut out = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '&' {
            if chars.peek() == Some(&'&') {
                chars.next();
                out.push('&');
            }
            continue;
        }
        out.push(ch);
    }
    out.trim()
        .trim_end_matches(['.', '…', ':', '⋯'])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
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
downloads|загрузки|下载|ダウンロード|다운로드";
    MAP.lines()
        .find(|line| line.split('|').nth(lang) == Some(s.as_str()))
        .map(|line| line.split('|').next().unwrap().to_owned())
}
#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(normalize_label("Save && Exit:"), "Save & Exit");
        assert_eq!(english("&Home\tCtrl+H", 0).as_deref(), Some("home"));
    }
    #[test]
    fn word_ribbon() {
        for text in "File|Home|Insert|Draw|Design|Layout|References|Mailings|Review|View|Help|Share|Themes|Colors|Fonts|Effects|Set as Default|Paragraph Spacing|Watermark|Page Color|Page Borders|Document Formatting|Page Background".split('|'){assert!(caption(&text.to_ascii_lowercase()).is_some())}
        assert_eq!(caption("share"), Some("Хуваалцах"));
        assert_eq!(caption("my document"), None);
    }
}
