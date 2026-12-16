//! Arabic and English text made comparable: diacritics and letter shapes folded, digits unified,
//! the article and joined particles taken off, filler words dropped.

/// Folds `text`: lower case, no Arabic diacritics or tatweel, one form for hamza, alef, yaa and
/// taa marbuta, ASCII digits, punctuation as spaces, and a space between digits and letters
/// ("2MB" reads as "2 mb").
pub fn fold(text: &str) -> String {
    // «####» is what a too narrow column shows; keep it as a word.
    let text = if text.contains("###") { text.replace('#', " ").trim().to_string() + " hashes" } else { text.to_string() };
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
            'ک' | 'گ' => 'ك',
            'چ' => 'ج',
            'پ' => 'ب',
            'ڤ' => 'ف',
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
    const PREFIXES: [&str; 11] = ["وهال", "وبال", "وكال", "هال", "بال", "كال", "وال", "فال", "ولل", "لل", "ال"];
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

/// The words of `text` that carry meaning, folded and stemmed.
pub fn tokens(text: &str) -> Vec<String> {
    fold(text).split(' ').filter(|w| !w.is_empty() && !FILLERS.contains(w)).map(stem).collect()
}

/// Words that say "I want" and the like, in folded form (only for reading details out of a
/// sentence; matching takes its own list from the lexicon).
const FILLERS: [&str; 12] = ["ابغي", "ابغا", "ابي", "اريد", "سو", "سوي", "لي", "a", "an", "the", "to", "please"];

fn is_latin(word: &str) -> bool {
    word.chars().any(|c| c.is_ascii_lowercase())
}

/// Latin letters for the Arabic consonants, to read «tajmeed» as «تجميد».
pub fn skeleton(word: &str) -> String {
    let mut out = String::new();
    if is_latin(word) {
        let mut latin = String::new();
        for c in word.chars() {
            match c {
                '2' | '3' => {}
                '5' => latin.push_str("kh"),
                '6' => latin.push('t'),
                '7' => latin.push('h'),
                '8' => latin.push_str("gh"),
                '9' => latin.push('s'),
                _ => latin.push(c),
            }
        }
        let latin = latin.replace("ch", "sh");
        let mut last = None;
        for c in latin.chars() {
            let vowel = "aeiouwy".contains(c);
            if !vowel && last != Some(c) {
                out.push(c);
            }
            last = Some(c);
        }
    } else {
        for c in word.chars() {
            out.push_str(match c {
                'ب' => "b",
                'ت' | 'ط' => "t",
                'ث' => "th",
                'ج' => "j",
                'ح' | 'ه' => "h",
                'خ' => "kh",
                'د' | 'ذ' | 'ض' => "d",
                'ر' => "r",
                'ز' | 'ظ' => "z",
                'س' | 'ص' => "s",
                'ش' => "sh",
                'غ' => "gh",
                'ف' => "f",
                'ق' => "q",
                'ك' => "k",
                'ل' => "l",
                'م' => "m",
                'ن' => "n",
                _ => "",
            });
        }
    }
    out
}

/// The edit distance between two words, swapped neighbours counting as one edit.
/// Anything above `limit` is reported as `limit + 1`.
pub fn distance(a: &str, b: &str, limit: usize) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > limit {
        return limit + 1;
    }
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut row = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            row[j] = (last[j] + 1).min(row[j - 1] + 1).min(last[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                row[j] = row[j].min(before[j - 2] + 1);
            }
        }
        if row.iter().all(|d| *d > limit) {
            return limit + 1;
        }
        before = last;
        last = row;
    }
    last[b.len()]
}
