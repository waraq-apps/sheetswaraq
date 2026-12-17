"""How cells look: number formats, fonts, colours, alignment, borders, conditional formatting."""
from catalogue_base import *

SEL = "{sel}"


def fmt(ident, ar, en, say, say_en, code, ctx="number", kind="number"):
    A(ident, ar, en, say, say_en,
      {"steps": [["home.numberFormat", {"range": "{body:a}", "code": code}]], "params": [column("a", "على أي عمود؟", "On which column?", kind)]}, ctx=ctx)


# ---- number formats ----
A("number_format", "تنسيق الأرقام", "Number format", "نسق الأرقام|تنسيق الأرقام|شكل الأرقام", "number format|format numbers", builtin("numfmt"), ctx="number")
A("date_format", "تنسيق التاريخ", "Date format", "نسق التاريخ|تنسيق التاريخ|شكل التاريخ|غير صيغة التاريخ", "date format|change date format", builtin("datefmt"), ctx="date")
fmt("currency_sar", "ريال سعودي", "Saudi riyal format", "خل الأرقام بالريال|حط رمز ريال|عملة ريال|المبلغ بالريال السعودي", "format as sar|riyal currency", '#,##0.00 "ر.س"')
fmt("currency_usd", "دولار", "US dollar format", "بالدولار|رمز دولار", "format as dollars|usd", "$#,##0.00")
fmt("currency_eur", "يورو", "Euro format", "باليورو|رمز يورو", "format as euro", "€#,##0.00")
fmt("currency_kwd", "دينار كويتي", "Kuwaiti dinar format", "بالدينار الكويتي", "kuwaiti dinar", '#,##0.000 "د.ك"')
fmt("currency_aed", "درهم إماراتي", "UAE dirham format", "بالدرهم الإماراتي", "dirham format", '#,##0.00 "د.إ"')
fmt("accounting_format", "تنسيق محاسبي", "Accounting format", "تنسيق محاسبي|السالب بين قوسين محاسبة", "accounting format", '#,##0.00;(#,##0.00);"-"')
fmt("thousands_separator", "فواصل الآلاف", "Thousands separator", "فواصل الآلاف|حط الفاصلة بين الآلاف", "thousands separator|comma style", "#,##0")
fmt("two_decimals", "خانتين عشريتين", "Two decimals", "حول لأرقام بفاصلة وخانتين|أرقام بفاصلة وخانتين|رقمين بعد الفاصلة|خانتين عشريتين", "two decimal places", "0.00")
fmt("no_decimals", "بدون كسور عشرية", "No decimals", "بدون فاصلة عشرية|شيل الأرقام بعد الفاصلة من العرض", "no decimals|hide decimals", "0")
fmt("percent_format", "تنسيق نسبة مئوية", "Percent format", "حولها نسبة|تنسيق بالمية|علامة %", "percent format|percentage style|show as percentage|as a percentage", "0.00%")
fmt("thousands_k", "عرض بالآلاف (K)", "Show in thousands", "اعرض بالألف|اختصر الأرقام الكبيرة|بالكي", "show in thousands|k format", '#,##0.0,"K"')
fmt("millions_m", "عرض بالملايين (M)", "Show in millions", "اعرض بالمليون|بالملايين", "show in millions", '#,##0.00,,"M"')
fmt("negative_red", "السالب بالأحمر (تنسيق)", "Negative numbers in red", "السالب أحمر بالتنسيق|القيم السالبة تطلع حمراء وبين قوسين", "negative red format", "#,##0.00;[Red]-#,##0.00")
fmt("zero_dash", "الصفر كشرطة", "Show zero as a dash", "الصفر يطلع شرطة|اخف الأصفار بشرطة", "dash for zero", '#,##0;-#,##0;"-"')
fmt("leading_zeros", "أصفار بادئة", "Leading zeros", "حافظ على الأصفار|أصفار قبل الرقم|رقم الموظف ستة خانات", "leading zeros|pad with zeros", "000000")
fmt("scientific_format", "صيغة علمية", "Scientific notation", "صيغة علمية", "scientific format", "0.00E+00")
fmt("fraction_format", "كسور", "Fraction format", "اعرض ككسر|نص وربع", "fraction format", "# ?/?")
fmt("time_format", "تنسيق الوقت", "Time format", "تنسيق الوقت|الساعة والدقيقة", "time format", "hh:mm", "date|number", "any")
fmt("duration_format", "مدة بالساعات فوق 24", "Hours over 24", "مجموع الساعات يتجاوز 24|مدة بالساعات", "duration format|over 24 hours", "[h]:mm", "number", "any")
fmt("text_format", "تنسيق كنص", "Text format", "خلها نص|الرقم الطويل يتحول علمي", "format as text|keep long numbers", "@", "number", "any")
fmt("general_format", "تنسيق عام", "General format", "تنسيق عام|رجع التنسيق الطبيعي للأرقام", "general format|reset number format", "General", "number", "any")
fmt("unit_kg", "إضافة وحدة كيلوغرام", "Kilogram unit", "أضف كجم للأرقام|وحدة وزن", "kg unit format", '#,##0 "كجم"')
fmt("unit_meter", "إضافة وحدة متر مربع", "Square metre unit", "أضف متر مربع|وحدة مساحة", "square meter format", '#,##0.00 "م²"')
A("more_decimals", "زيادة خانة عشرية", "Increase decimals", "زد خانة عشرية|خانات أكثر", "increase decimals", cmd("home.increaseDecimal", {"range": SEL}), ctx="number")
A("less_decimals", "تقليل خانة عشرية", "Decrease decimals", "قلل الخانات العشرية|خانات أقل", "decrease decimals", cmd("home.decreaseDecimal", {"range": SEL}), ctx="number")
A("format_cells_dialog", "نافذة تنسيق الخلايا", "Format cells dialog", "تنسيق الخلايا|خيارات التنسيق|نافذة التنسيق", "format cells|formatting options", dialog("formatCells"))

# ---- font ----
def sel(ident, ar, en, say, say_en, command, **params):
    A(ident, ar, en, say, say_en, cmd(command, {"range": SEL, **params}))


sel("bold", "خط عريض", "Bold", "خط عريض|غامق|بولد|عرض الخط", "bold|make it bold", "home.bold")
sel("italic", "خط مائل", "Italic", "خط مائل|إيتالك", "italic", "home.italic")
sel("underline", "تسطير", "Underline", "تسطير|ضع خط تحت", "underline", "home.underline")
sel("double_underline", "خط مزدوج", "Double underline", "خطين تحت|تسطير مزدوج", "double underline", "home.doubleUnderline")
sel("strikethrough", "يتوسطه خط", "Strikethrough", "خط في النص|اشطب الكلام|شطب", "strikethrough|cross out", "home.strikethrough")
sel("superscript", "نص مرتفع", "Superscript", "نص مرتفع|أس علوي", "superscript", "home.superscript")
sel("subscript", "نص منخفض", "Subscript", "نص منخفض|رمز سفلي", "subscript", "home.subscript")
sel("bigger_font", "تكبير الخط", "Bigger font", "كبر الخط|الخط صغير", "increase font size|bigger text", "home.increaseFontSize")
sel("smaller_font", "تصغير الخط", "Smaller font", "صغر الخط|الخط كبير", "decrease font size|smaller text", "home.decreaseFontSize")
A("font_size", "حجم الخط", "Font size", "حجم الخط|خل الخط 14|مقاس الخط", "font size|set size",
  cmd("home.fontSize", {"range": SEL, "size": "{n}"}, params=[number("n", "كم الحجم؟", "What size?", (11, 14, 18))]))
A("font_name", "نوع الخط", "Font", "غير الخط|نوع الخط|خط عربي حلو", "change font|font family",
  options(("IBM Plex Sans Arabic", "IBM Plex Sans Arabic", [step("home.fontName", range=SEL, name="IBM Plex Sans Arabic")]),
          ("Calibri", "Calibri", [step("home.fontName", range=SEL, name="Calibri")]),
          ("Arial", "Arial", [step("home.fontName", range=SEL, name="Arial")])))
A("font_color", "لون الخط", "Font colour", "لون الخط|خل الكتابة حمراء|لون النص", "font color|text colour", cmd("home.fontColor", {"range": SEL, "color": "{color}"}, params=[color()]))
A("fill_color", "تعبئة لون الخلية", "Fill colour", "لون الخلية|ظلل المحدد|خلفية ملونة|لون التعبئة|لون الخلايا", "fill color|highlight cells|background colour|color the cells|make cells yellow", cmd("home.fillColor", {"range": SEL, "color": "{color}"}, params=[color()]))
A("no_fill", "إزالة لون الخلية", "Remove fill", "شيل لون الخلية|بدون تعبئة|امسح التظليل", "no fill|remove highlight", cmd("home.fillColor", {"range": SEL, "color": "none"}))
A("color_header", "تلوين صف العناوين", "Colour the header row", "لون العناوين|خل صف العناوين ملون|ابرز العناوين", "color the header|style header row",
  options(("أزرق وكتابة بيضاء", "Blue, white text", [step("home.fillColor", range="{header_range}", color="#1473E6"), step("home.fontColor", range="{header_range}", color="#FFFFFF"), step("home.bold", range="{header_range}", on=True)]),
          ("أخضر فاتح", "Light green", [step("home.fillColor", range="{header_range}", color="#E1F2E6"), step("home.bold", range="{header_range}", on=True)]),
          ("رمادي", "Grey", [step("home.fillColor", range="{header_range}", color="#EBEBEB"), step("home.bold", range="{header_range}", on=True)])))
A("zebra_rows", "تظليل صف وصف", "Banded rows", "ظلل صف وصف|ألوان متبادلة|صفوف مخططة|زيبرا", "banded rows|zebra stripes|alternate shading",
  steps(step("home.conditionalFormat", range="{body_range}", rule={"type": "expression", "formula": "MOD(ROW(),2)=0", "style": {"fill": "#F2F2F2"}})))

# ---- alignment ----
sel("align_right", "محاذاة لليمين", "Align right", "محاذاة يمين|خل الكلام على اليمين", "align right", "home.alignRight")
sel("align_left", "محاذاة لليسار", "Align left", "محاذاة يسار|خل الكلام على اليسار", "align left", "home.alignLeft")
sel("align_center", "توسيط", "Centre", "وسط الكلام|توسيط|في النص", "center text|align center", "home.alignCenter")
sel("align_middle", "توسيط عمودي", "Middle align", "توسيط عمودي|في منتصف الارتفاع", "align middle|vertical center", "home.alignMiddle")
sel("align_top", "محاذاة للأعلى", "Top align", "محاذاة فوق", "align top", "home.alignTop")
sel("justify", "ضبط النص", "Justify", "ضبط الكلام من الجهتين", "justify", "home.justify")
sel("wrap_text", "التفاف النص", "Wrap text", "التفاف النص|الكلام طالع برا الخلية|خلي النص في سطرين|النص يلف", "wrap text|text overflows", "home.wrapText")
sel("shrink_to_fit", "تقليص ليلائم", "Shrink to fit", "صغر الكلام ليناسب الخلية", "shrink to fit", "home.shrinkToFit")
sel("indent_more", "زيادة المسافة البادئة", "Increase indent", "مسافة بادئة|ادخل الكلام شوي", "increase indent", "home.increaseIndent")
sel("indent_less", "تقليل المسافة البادئة", "Decrease indent", "قلل المسافة البادئة", "decrease indent", "home.decreaseIndent")
A("vertical_text", "نص عمودي أو مائل", "Rotate text", "الكلام عمودي|ميل النص|دور الكتابة", "rotate text|vertical text",
  options(("للأعلى", "Up", [step("home.orientation", range=SEL, angle=90)]), ("مائل 45", "Angled", [step("home.orientation", range=SEL, angle=45)]),
          ("عمودي مكدس", "Stacked", [step("home.orientation", range=SEL, angle="vertical")])))
A("title_across", "توسيط العنوان فوق الأعمدة", "Centre a title across columns", "وسط العنوان فوق الجدول|عنوان في منتصف الأعمدة", "center across selection|title over columns",
  options(("توسيط عبر التحديد (أفضل من الدمج)", "Centre across selection (better than merge)", [step("home.formatCells", range=SEL, style={"align": {"h": "CenterAcross"}})]),
          ("دمج وتوسيط", "Merge and centre", [step("home.mergeCenter", range=SEL)])))
sel("merge_cells", "دمج الخلايا", "Merge cells", "ادمج الخلايا|دمج خلايا", "merge cells", "home.mergeCells")
sel("merge_across", "دمج كل صف على حدة", "Merge across", "دمج كل صف لحاله", "merge across", "home.mergeAcross")
sel("unmerge_cells", "فك دمج الخلايا", "Unmerge", "فك الدمج|افصل الخلايا المدموجة", "unmerge|split merged cells", "home.unmergeCells")

# ---- borders and styles ----
def border(ident, ar, en, say, say_en, preset):
    A(ident, ar, en, say, say_en, cmd("home.borders", {"range": SEL, "preset": preset}))


border("borders_all", "حدود لكل الخلايا", "All borders", "حط حدود|خطوط الجدول|إطارات للخلايا", "all borders|add borders|grid lines on cells", "all")
border("borders_outside", "إطار خارجي", "Outside border", "إطار خارجي|برواز حول الجدول", "outside border|box around", "outside")
border("borders_thick", "إطار سميك", "Thick border", "إطار سميك|برواز عريض", "thick box border", "thickOutside")
border("borders_none", "إزالة الحدود", "No borders", "شيل الحدود|بدون إطارات", "remove borders|no borders", "none")
border("borders_bottom", "خط سفلي للخلايا", "Bottom border", "خط تحت الصف|حد سفلي", "bottom border", "bottom")
border("borders_total", "خط المجموع (مزدوج سفلي)", "Total line", "خط المجموع المحاسبي|خط علوي وسفلي مزدوج", "total line border", "topDoubleBottom")


def style(ident, ar, en, say, say_en, name):
    A(ident, ar, en, say, say_en, cmd("home.cellStyle", {"range": SEL, "name": name}))


style("style_good", "نمط جيد", "Good style", "نمط أخضر جيد", "good style", "Good")
style("style_bad", "نمط سيئ", "Bad style", "نمط أحمر سيئ", "bad style", "Bad")
style("style_neutral", "نمط محايد", "Neutral style", "نمط أصفر محايد", "neutral style", "Neutral")
style("style_title", "نمط عنوان رئيسي", "Title style", "خليه عنوان رئيسي|عنوان كبير", "title style|big title", "Title")
style("style_heading", "نمط عنوان فرعي", "Heading style", "عنوان فرعي", "heading style", "Heading 1")
style("style_total", "نمط المجموع", "Total style", "نمط سطر الإجمالي", "total style", "Total")
style("style_normal", "النمط العادي", "Normal style", "رجع النمط العادي", "normal style", "Normal")
A("format_as_table", "تنسيق كجدول", "Format as table", "جدول|سو جدول|حولها جدول|حول لجدول منسق|نسق كجدول", "format as table|make a table|nice table", builtin("table"), kw="نسق|منسق")
A("table_totals", "صف مجموع للجدول", "Table total row", "صف الإجمالي في الجدول|شغل صف المجموع", "table total row", cmd("table.totalRow", {"on": True}))
A("table_remove", "تحويل الجدول إلى نطاق عادي", "Convert table to range", "الغ تنسيق الجدول|رجعه نطاق عادي", "convert table to range|remove table", cmd("table.convertToRange"))
A("table_banded_cols", "أعمدة مظللة في الجدول", "Banded columns", "ظلل الأعمدة في الجدول", "banded columns", cmd("table.bandedColumns", {"on": True}))
A("table_first_col", "إبراز العمود الأول في الجدول", "Bold first column", "ابرز العمود الأول", "emphasize first column", cmd("table.firstColumn", {"on": True}))
A("table_resize", "توسيع الجدول ليشمل البيانات", "Resize table", "وسع الجدول|الصفوف الجديدة برا الجدول", "resize table", cmd("table.resize", {"range": "{range}"}))
A("table_pivot", "ملخص من الجدول", "Summarise table with pivot", "لخص الجدول|محوري من الجدول", "summarize table with pivot", cmd("table.summarizePivot"))
A("format_painter", "نسخ التنسيق", "Format painter", "انسخ التنسيق|فرشاة التنسيق|نفس شكل الخلية", "format painter|copy formatting", cmd("edit.formatPainter"))
A("paste_formats", "لصق التنسيق فقط", "Paste formats only", "الصق التنسيق فقط", "paste formats", cmd("edit.pasteSpecial", {"what": "formats"}))
A("clear_formats", "مسح التنسيق", "Clear formatting", "امسح التنسيق|شيل الألوان والحدود|رجعه عادي", "clear formatting|remove formatting", builtin("clear"))
A("theme_change", "تغيير سمة المصنف", "Change workbook theme", "غير ألوان الملف كله|سمة المصنف|ثيم", "change theme|workbook colors",
  options(("ورق", "Waraq", [step("pageLayout.theme", name="Waraq")]), ("محيط", "Ocean", [step("pageLayout.theme", name="Ocean")]), ("مرج", "Meadow", [step("pageLayout.theme", name="Meadow")])))

# ---- column and row sizes ----
A("autofit_columns", "ضبط عرض الأعمدة", "Fit column widths", "وسع الأعمدة|ضبط عرض الأعمدة|الكلام مقصوص|علامات ##### في الخلية|الأرقام طالعة ####|طالعة ####", "autofit columns|fit column width|column too narrow|shows ####", builtin("autofit"), kw="عرض")
A("autofit_rows", "ضبط ارتفاع الصفوف", "Fit row heights", "ضبط ارتفاع الصفوف", "autofit row height", cmd("home.autofitRowHeight", {"rows": "{sel_rows}"}))
A("column_width", "عرض محدد للأعمدة", "Set column width", "حدد عرض العمود|كبر العمود", "set column width|wider column",
  cmd("home.columnWidth", {"cols": "{sel_cols}", "width": "{n}"}, params=[number("n", "العرض بالبكسل؟", "Width in pixels?", (80, 120, 200))]))
A("row_height", "ارتفاع محدد للصفوف", "Set row height", "حدد ارتفاع الصف|كبر الصفوف", "set row height|taller rows",
  cmd("home.rowHeight", {"rows": "{sel_rows}", "height": "{n}"}, params=[number("n", "الارتفاع بالبكسل؟", "Height in pixels?", (20, 30, 45))]))


# ---- conditional formatting ----
def cf(ident, ar, en, say, say_en, rule, params=(), ctx="number", kind="number", extra_opts=None):
    p = [column("a", "على أي عمود؟", "On which column?", kind)] + list(params)
    A(ident, ar, en, say, say_en, {"steps": [["home.conditionalFormat", {"range": "{body:a}", "rule": rule}]], "params": p}, ctx=ctx)


A("conditional_colors", "تلوين شرطي", "Conditional colours", "تنسيق شرطي|لون حسب القيمة|تلوين|ميز الأرقام", "conditional formatting|color by value|highlight", builtin("colors"))
cf("color_negative", "تلوين السالب بالأحمر", "Negative numbers in red", "لون الأرقام السالبة|لون السالب أحمر|خل الأحمر للسالب|الخسائر بالأحمر", "highlight negative|color negative numbers red",
   {"type": "cellIs", "operator": "less", "value": "0", "preset": "lightRedFillDarkRedText"})
cf("color_positive", "تلوين الموجب بالأخضر", "Positive numbers in green", "لون الموجب أخضر|الأرباح بالأخضر", "highlight positive|profits green",
   {"type": "cellIs", "operator": "greater", "value": "0", "preset": "greenFillDarkGreenText"})
NEED = number("n", "من كم؟", "Compared with?", (0, 50, 1000))
cf("color_less_than", "تلوين الأقل من رقم", "Highlight below a number", "لون الأقل من|ظلل اللي تحت|الأقل من 50 بالأحمر", "highlight less than|color values below",
   {"type": "cellIs", "operator": "less", "value": "{n}", "style": {"fill": "{color}"}}, [NEED, color()])
cf("color_greater_than", "تلوين الأكبر من رقم", "Highlight above a number", "لون الأكبر من|ظلل اللي فوق|الأكثر من 1000 بالأخضر", "highlight greater than|color values above",
   {"type": "cellIs", "operator": "greater", "value": "{n}", "style": {"fill": "{color}"}}, [NEED, color()])
cf("color_equal", "تلوين المساوي لقيمة", "Highlight equal to a value", "لون اللي يساوي|ظلل قيمة معينة", "highlight equal to",
   {"type": "cellIs", "operator": "equal", "value": "{text}", "style": {"fill": "{color}"}}, [text("text", "أي قيمة؟", "Which value?"), color()], "text|number", "any")
cf("color_between", "تلوين ما بين رقمين", "Highlight between two numbers", "لون اللي بين|ظلل ما بين رقمين", "highlight between",
   {"type": "cellIs", "operator": "between", "value": "{n}", "value2": "{m}", "preset": "yellowFillDarkYellowText"}, [number("n", "من؟", "From?"), number("m", "إلى؟", "To?")])
cf("color_text_contains", "تلوين ما يحتوي نصًا", "Highlight text containing", "لون اللي فيه كلمة|ظلل الخلايا التي تحتوي", "highlight text containing",
   {"type": "containsText", "text": "{text}", "style": {"fill": "{color}"}}, [text("text", "أي كلمة؟", "Which word?"), color()], "text", "any")
cf("color_status", "تلوين حسب الحالة (مدفوع/معلق)", "Colour by status word", "لون المدفوع أخضر|لون المتأخر أحمر|ألوان الحالة", "color paid green|status colours",
   {"type": "containsText", "text": "{text}", "preset": "greenFillDarkGreenText"}, [text("text", "أي حالة؟", "Which status?", ("مدفوع", "مكتمل", "ناجح"))], "text", "any")
cf("color_top10", "تظليل أعلى 10", "Highlight top 10", "ظلل أعلى 10|لون أكبر القيم|أفضل عشرة", "top 10 highlight|highlight largest",
   {"type": "top10", "rank": 10, "preset": "greenFillDarkGreenText"})
cf("color_bottom10", "تظليل أقل 10", "Highlight bottom 10", "ظلل أقل 10|لون أصغر القيم|أسوأ عشرة", "bottom 10 highlight|highlight smallest",
   {"type": "top10", "rank": 10, "bottom": True, "preset": "lightRedFillDarkRedText"})
cf("color_top_percent", "تظليل أعلى 10 بالمية", "Highlight top 10 percent", "أعلى عشرة بالمية", "top ten percent", {"type": "top10", "rank": 10, "percent": True, "preset": "greenFillDarkGreenText"})
cf("color_above_average", "تظليل فوق المتوسط", "Highlight above average", "لون القيم العالية|ظلل القيم العالية|لون فوق المتوسط|أعلى من المعدل ظلله", "highlight above average", {"type": "aboveAverage", "preset": "greenFillDarkGreenText"})
cf("color_below_average", "تظليل تحت المتوسط", "Highlight below average", "لون تحت المتوسط", "highlight below average", {"type": "aboveAverage", "below": True, "preset": "lightRedFillDarkRedText"})
cf("color_scale", "تدرّج ألوان", "Colour scale", "تدرج ألوان|خريطة حرارية|ألوان حسب الحجم", "color scale|heat map", {"type": "colorScale", "colors": ["#F8696B", "#FFEB84", "#63BE7B"]})
cf("data_bars", "أشرطة البيانات", "Data bars", "شريط بيانات|أعمدة داخل الخلايا|أشرطة تقدم", "data bars|progress bars", {"type": "dataBar", "color": "#63BE7B"})
cf("icon_arrows", "أيقونات أسهم", "Arrow icons", "أسهم صعود ونزول|أيقونات أسهم", "arrow icons|up down arrows", {"type": "iconSet", "set": "3Arrows"})
cf("icon_traffic", "إشارات مرور", "Traffic light icons", "إشارة مرور|دوائر أحمر أصفر أخضر", "traffic lights icons", {"type": "iconSet", "set": "3TrafficLights1"})
cf("color_blanks", "تظليل الفارغ", "Highlight blanks", "لون الفاضي|ظلل الخلايا الناقصة", "highlight blank cells|missing data", {"type": "blanks", "style": {"fill": "#FFF2CC"}}, (), "", "any")
cf("color_errors", "تظليل الأخطاء", "Highlight errors", "لون الأخطاء|وين الخلايا الخطأ", "highlight errors", {"type": "errors", "preset": "lightRedFillDarkRedText"}, (), "", "any")
cf("color_today", "تظليل تواريخ اليوم", "Highlight today", "لون تاريخ اليوم", "highlight today", {"type": "timePeriod", "period": "today", "preset": "yellowFillDarkYellowText"}, (), "date", "date")
cf("color_this_week", "تظليل هذا الأسبوع", "Highlight this week", "لون تواريخ هذا الأسبوع", "highlight this week", {"type": "timePeriod", "period": "thisWeek", "preset": "yellowFillDarkYellowText"}, (), "date", "date")
cf("color_this_month", "تظليل هذا الشهر", "Highlight this month", "لون تواريخ هذا الشهر", "highlight this month", {"type": "timePeriod", "period": "thisMonth", "preset": "yellowFillDarkYellowText"}, (), "date", "date")
cf("color_overdue", "تظليل التواريخ المتأخرة", "Highlight overdue dates", "لون المتأخرة|التواريخ الفائتة بالأحمر|منتهي الصلاحية أحمر", "highlight overdue|past dates red",
   {"type": "expression", "formula": "AND({a}{row1}<TODAY(),{a}{row1}<>\"\")", "preset": "lightRedFillDarkRedText"}, (), "date", "date")
cf("color_expiring", "تظليل ما يقترب من الانتهاء", "Highlight expiring soon", "اللي قرب ينتهي لونه|باقي 30 يوم", "expiring soon highlight",
   {"type": "expression", "formula": "AND({a}{row1}>=TODAY(),{a}{row1}<=TODAY()+{n})", "preset": "yellowFillDarkYellowText"}, [number("n", "خلال كم يوم؟", "Within how many days?", (15, 30, 60))], "date", "date")
A("color_whole_row", "تلوين الصف كامل حسب شرط", "Highlight the whole row", "لون الصف كله|ظلل السطر إذا", "highlight entire row",
  {"steps": [["home.conditionalFormat", {"range": "{body_range}", "rule": {"type": "expression", "formula": "${a}{row1}=\"{text}\"", "style": {"fill": "{color}"}}}]],
   "params": [column("a", "الشرط على أي عمود؟", "Condition column?"), text("text", "يساوي ماذا؟", "Equal to?"), color()]})
A("clear_rules", "إزالة التنسيق الشرطي", "Clear conditional formats", "شيل التنسيق الشرطي|امسح القواعد|شيل ألوان الشرط", "clear conditional formatting|remove rules", cmd("home.clearRules", {"range": "{range}"}))
A("manage_rules", "إدارة قواعد التنسيق", "Manage rules", "قواعد التنسيق الشرطي|عدل القاعدة", "manage rules", dialog("manageRules"))
