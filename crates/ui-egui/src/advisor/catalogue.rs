//! What the advisor can do in SheetsWaraq, and the ways people ask for it.

use waraq_advisor::ActionDef;

macro_rules! action {
    ($id:literal, $ar:literal, $en:literal, [$($p:literal),+], [$($k:literal),*]) => {
        ActionDef { id: $id, title_ar: $ar, title_en: $en, phrases: &[$($p),+], keywords: &[$($k),*] }
    };
}

pub(super) static CATALOGUE: [ActionDef; 17] = [
    action!("sort", "ترتيب البيانات", "Sort", ["رتب", "ترتيب", "رتب حسب", "فرز حسب", "sort", "sort by", "order by"], ["تنازلي", "تصاعدي", "ابجدي", "عمود", "تاريخ"]),
    action!("filter", "تصفية (فلتر)", "Filter", ["صفي", "تصفيه", "فلتر", "فلتره", "اعرض فقط", "ورني فقط", "اخف الباقي", "filter", "show only"], ["فقط", "only"]),
    action!(
        "dedupe",
        "حذف التكرار",
        "Remove duplicates",
        ["احذف المكرر", "شيل المكرر", "حذف التكرار", "المكررات", "بدون تكرار", "remove duplicates", "duplicates", "dedupe"],
        ["مكرر", "تكرار", "duplicate"]
    ),
    action!(
        "table",
        "تنسيق كجدول",
        "Format as table",
        ["جدول", "سو جدول", "حولها جدول", "نسق كجدول", "تنسيق جدول", "format as table", "make a table", "table"],
        ["ارقام", "بيانات", "نسق"]
    ),
    action!(
        "chart",
        "رسم مخطط",
        "Insert chart",
        ["مخطط", "رسم بياني", "رسمه بيانيه", "شارت", "ارسم", "مخطط دائري", "مخطط اعمده", "مخطط خطي", "chart", "graph", "plot", "pie chart", "bar chart"],
        ["دائري", "اعمده", "خطي", "بياني"]
    ),
    action!(
        "pivot",
        "ملخص (جدول محوري)",
        "Pivot summary",
        ["جدول ملخص", "جدول محوري", "ملخص", "لخص", "اجمالي لكل", "مجموع لكل", "pivot", "pivot table", "summary", "summarize", "total per"],
        ["اجمالي", "لكل"]
    ),
    action!(
        "colors",
        "تلوين شرطي",
        "Conditional colours",
        ["لون", "تلوين", "تنسيق شرطي", "ميز الاكبر", "لون الخلايا", "conditional formatting", "color scale", "highlight", "color"],
        ["اكبر", "احمر", "اخضر", "شرطي"]
    ),
    action!(
        "freeze",
        "تثبيت العناوين",
        "Freeze headers",
        ["ثبت", "تثبيت", "ثبت العنوان", "ثبت الصف الاول", "تجميد", "freeze", "freeze header", "freeze top row", "pin header"],
        ["عنوان", "صف", "عمود"]
    ),
    action!(
        "split",
        "تقسيم عمود",
        "Split a column",
        ["قسم العمود", "افصل العمود", "تقسيم", "فصل الاسم", "نص الي اعمده", "split", "split column", "text to columns"],
        ["افصل", "قسم", "عمود"]
    ),
    action!(
        "merge",
        "دمج عمودين",
        "Merge columns",
        ["ادمج", "دمج", "ادمج العمودين", "اجمع العمودين", "دمج اعمده", "merge columns", "combine columns", "concatenate", "merge"],
        ["عمودين", "اعمده", "join"]
    ),
    action!(
        "numfmt",
        "تنسيق الأرقام",
        "Number format",
        ["تنسيق الارقام", "نسق الارقام", "فواصل الالاف", "عمله", "ريال", "كسور عشريه", "number format", "currency", "thousands separator", "decimals"],
        ["ارقام", "مبلغ"]
    ),
    action!(
        "datefmt",
        "تنسيق التاريخ",
        "Date format",
        ["تنسيق التاريخ", "صيغه التاريخ", "شكل التاريخ", "غير التاريخ", "date format", "format dates"],
        ["تاريخ", "هجري"]
    ),
    action!(
        "pdf",
        "تصدير PDF",
        "Export to PDF",
        ["pdf", "صدر pdf", "تصدير pdf", "بي دي اف", "حولها pdf", "export pdf", "save as pdf"],
        ["صدر", "تصدير", "طباعه", "export"]
    ),
    action!(
        "shrink",
        "تصغير حجم الملف",
        "Reduce file size",
        ["اصغر الملف", "صغر الملف", "تصغير الملف", "قلل حجم الملف", "خفف الملف", "الملف كبير", "الملف ثقيل", "reduce file size", "compress", "make file smaller"],
        ["حجم", "ملف", "ميجا", "size"]
    ),
    action!(
        "totals",
        "صف المجموع",
        "Totals row",
        ["اجمع", "المجموع", "صف المجموع", "اجمالي الاعمده", "متوسط", "sum", "total", "totals row", "add totals", "average"],
        ["ارقام"]
    ),
    action!(
        "autofit",
        "ضبط عرض الأعمدة",
        "Fit column widths",
        ["وسع الاعمده", "ضبط الاعمده", "عرض الاعمده", "الكلام مقطوع", "autofit", "fit columns", "column width"],
        ["عرض", "وسع"]
    ),
    action!(
        "clear",
        "مسح التنسيق",
        "Clear formatting",
        ["امسح التنسيق", "شيل التنسيق", "ازل التنسيق", "امسح الالوان", "شيل الالوان", "clear formatting", "clear formats", "remove colors"],
        ["امسح", "تنسيق"]
    ),
];
