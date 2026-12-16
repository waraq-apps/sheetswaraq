//! An amount written out in Arabic words («تفقيط»).

const ONES: [&str; 20] = [
    "", "واحد", "اثنان", "ثلاثة", "أربعة", "خمسة", "ستة", "سبعة", "ثمانية", "تسعة", "عشرة", "أحد عشر", "اثنا عشر", "ثلاثة عشر", "أربعة عشر",
    "خمسة عشر", "ستة عشر", "سبعة عشر", "ثمانية عشر", "تسعة عشر",
];
const TENS: [&str; 10] = ["", "", "عشرون", "ثلاثون", "أربعون", "خمسون", "ستون", "سبعون", "ثمانون", "تسعون"];
const HUNDREDS: [&str; 10] = ["", "مائة", "مائتان", "ثلاثمائة", "أربعمائة", "خمسمائة", "ستمائة", "سبعمائة", "ثمانمائة", "تسعمائة"];
/// One, two, a few (3 to 10), many.
const SCALES: [[&str; 4]; 4] = [
    ["", "", "", ""],
    ["ألف", "ألفان", "آلاف", "ألفًا"],
    ["مليون", "مليونان", "ملايين", "مليونًا"],
    ["مليار", "ملياران", "مليارات", "مليارًا"],
];

fn below_thousand(n: u64) -> String {
    let (hundreds, rest) = (n / 100, n % 100);
    let mut parts = Vec::new();
    if hundreds > 0 {
        parts.push(HUNDREDS.get(hundreds as usize).copied().unwrap_or_default().to_string());
    }
    if rest >= 20 {
        let (tens, ones) = (rest / 10, rest % 10);
        let tens = TENS.get(tens as usize).copied().unwrap_or_default();
        parts.push(match ONES.get(ones as usize).copied().unwrap_or_default() {
            "" => tens.to_string(),
            one => format!("{one} و{tens}"),
        });
    } else if rest > 0 {
        parts.push(ONES.get(rest as usize).copied().unwrap_or_default().to_string());
    }
    parts.join(" و")
}

/// A whole number in words.
pub(super) fn words(n: u64) -> String {
    if n == 0 {
        return "صفر".into();
    }
    let mut parts = Vec::new();
    for (power, names) in SCALES.iter().enumerate().rev() {
        let group = n / 1000u64.pow(power as u32) % if power == 3 { 1_000_000 } else { 1000 };
        if group == 0 {
            continue;
        }
        if power == 0 {
            parts.push(below_thousand(group));
            continue;
        }
        let [one, two, few, many] = *names;
        parts.push(match group {
            1 => one.to_string(),
            2 => two.to_string(),
            _ => match group % 100 {
                3..=10 => format!("{} {few}", below_thousand(group)),
                0..=2 => format!("{} {one}", below_thousand(group)),
                _ => format!("{} {many}", below_thousand(group)),
            },
        });
    }
    parts.join(" و")
}

/// «فقط … ريالًا و… هللة لا غير».
pub(super) fn amount(value: f64, currency: &str, small: &str) -> Option<String> {
    if !value.is_finite() || value.abs() >= 1e12 {
        return None;
    }
    let cents = (value.abs() * 100.0).round() as u64;
    let (whole, part) = (cents / 100, cents % 100);
    let sign = if value < 0.0 && cents > 0 { "سالب " } else { "" };
    let fraction = if part > 0 { format!(" و{} {small}", words(part)) } else { String::new() };
    Some(format!("فقط {sign}{} {currency}{fraction} لا غير", words(whole)))
}

#[cfg(test)]
mod tests {
    use super::{amount, words};

    #[test]
    fn numbers_in_words() {
        assert_eq!(words(21), "واحد وعشرون");
        assert_eq!(words(2000), "ألفان");
        assert_eq!(words(1_250), "ألف ومائتان وخمسون");
        assert_eq!(words(5_003), "خمسة آلاف وثلاثة");
        assert_eq!(words(15_000_000), "خمسة عشر مليونًا");
        assert_eq!(amount(100.5, "ريال", "هللة").as_deref(), Some("فقط مائة ريال وخمسون هللة لا غير"));
    }
}
