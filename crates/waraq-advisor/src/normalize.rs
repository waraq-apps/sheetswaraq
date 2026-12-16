//! Arabic and English text made comparable: diacritics and letter shapes folded, digits unified,
//! the article and joined particles taken off, filler words dropped.

/// Folds `text`: lower case, no Arabic diacritics or tatweel, one form for hamza, alef, yaa and
/// taa marbuta, ASCII digits, punctuation as spaces, and a space between digits and letters
/// ("2MB" reads as "2 mb").
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut last_digit: Option<bool> = None;
    for (i, &raw) in chars.iter().enumerate() {
        let c = match raw {
            '\u{0610}'..='\u{061A}' | '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{06D6}'..='\u{06ED}' | '\u{0640}' => continue,
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' | 'ئ' | 'ی' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            'ک' => 'ك',
            '٠'..='٩' => char::from(b'0' + (raw as u32 - '٠' as u32) as u8),
            '۰'..='۹' => char::from(b'0' + (raw as u32 - '۰' as u32) as u8),
            '٫' => '.',
            '٬' => continue,
            _ => raw,
        };
        let digit_at = |j: usize| chars.get(j).is_some_and(|x| x.is_numeric());
        // A decimal point stays inside its number.
        let decimal = c == '.' && last_digit == Some(true) && digit_at(i + 1);
        if c.is_alphanumeric() || decimal {
            let digit = c.is_numeric() || decimal;
            if last_digit.is_some_and(|d| d != digit) {
                out.push(' ');
            }
            last_digit = Some(digit);
            out.extend(c.to_lowercase());
        } else {
            last_digit = None;
            out.push(' ');
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Takes the Arabic article, joined particles and object pronouns off a folded word.
pub fn stem(word: &str) -> String {
    const PREFIXES: [&str; 9] = ["وبال", "وكال", "بال", "كال", "وال", "فال", "ولل", "لل", "ال"];
    let len = |s: &str| s.chars().count();
    let mut w = word;
    if let Some(rest) = PREFIXES.iter().find_map(|p| w.strip_prefix(p).filter(|r| len(r) >= 2)) {
        w = rest;
    } else if len(w) >= 4
        && let Some(rest) = w.strip_prefix('و')
    {
        w = rest;
    }
    if len(w) >= 5
        && let Some(rest) = w.strip_suffix("ها").or_else(|| w.strip_suffix("هم"))
    {
        w = rest;
    }
    w.to_string()
}

/// Words that say "I want" and the like, in folded form.
const FILLERS: [&str; 44] = [
    "ابغي",
    "ابغا",
    "ابي",
    "اريد",
    "ودي",
    "محتاج",
    "احتاج",
    "عايز",
    "بدي",
    "سو",
    "سوي",
    "اعمل",
    "لي",
    "لو",
    "سمحت",
    "من",
    "في",
    "علي",
    "عن",
    "هذي",
    "هذا",
    "هذه",
    "ذي",
    "الي",
    "ممكن",
    "اللي",
    "كل",
    "مع",
    "يا",
    "a",
    "an",
    "the",
    "to",
    "of",
    "i",
    "want",
    "need",
    "please",
    "my",
    "this",
    "these",
    "me",
    "can",
    "you",
];

/// The words of `text` that carry meaning, folded and stemmed.
pub fn tokens(text: &str) -> Vec<String> {
    fold(text).split(' ').filter(|w| !w.is_empty() && !FILLERS.contains(w)).map(stem).collect()
}

/// Whether two stemmed words are one typo apart (one letter added, dropped, changed or swapped).
/// Short words must match exactly: «صغر» and «صفر» are different words.
pub fn close(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len() < 4 || b.len() < 4 || a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let first = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let rest = |s: &[char], from: usize| s.get(from..).unwrap_or(&[]).to_vec();
    if a.len() == b.len() {
        let swapped = a.get(first) == b.get(first + 1) && a.get(first + 1) == b.get(first) && rest(&a, first + 2) == rest(&b, first + 2);
        rest(&a, first + 1) == rest(&b, first + 1) || swapped
    } else {
        let (long, short) = if a.len() > b.len() { (&a, &b) } else { (&b, &a) };
        rest(long, first + 1) == rest(short, first)
    }
}
