"""Sorting, filtering, cleaning, duplicates, splitting and joining."""
from catalogue_base import *

# ---- sort and filter ----
A("sort_data", "ترتيب البيانات", "Sort", "رتب|رتب البيانات|ترتيب|رتب حسب|فرز|فرز حسب|رتب العمود", "sort|sort by|order by|sort the data", builtin("sort"), kw="تنازلي|تصاعدي|عمود")
A("sort_by_date", "ترتيب حسب التاريخ", "Sort by date", "رتب حسب التاريخ|رتب التواريخ|من الأقدم للأحدث|من الأحدث للأقدم", "sort by date|oldest to newest|newest to oldest", builtin("sort"), ctx="date")
A("sort_alpha", "ترتيب أبجدي", "Sort alphabetically", "رتب أبجدي|رتب الأسماء|ترتيب هجائي|رتب من الألف للياء", "sort alphabetically|a to z|sort names", builtin("sort"), ctx="text")
A("sort_largest", "ترتيب من الأكبر", "Sort largest first", "رتب من الأكبر للأصغر|رتب من الأعلى|رتب من الأصغر للأكبر", "sort largest to smallest|sort smallest to largest|highest first", builtin("sort"), ctx="number")
A("sort_two_columns", "ترتيب بعمودين", "Sort by two columns", "رتب حسب عمودين|رتب حسب العمود ثم|ترتيب متعدد المستويات", "sort by two columns|multi level sort|then sort by",
  options(("عمودين تصاعدي", "Both ascending", [step("data.sort", range="{range}", header="{header}", keys=[{"column": "{a}", "order": "asc"}, {"column": "{b}", "order": "asc"}])]),
          ("الأول تصاعدي والثاني تنازلي", "First up, second down", [step("data.sort", range="{range}", header="{header}", keys=[{"column": "{a}", "order": "asc"}, {"column": "{b}", "order": "desc"}])]),
          params=[column("a", "أرتب أولًا حسب أي عمود؟", "Sort first by which column?"), column("b", "وبعدها؟", "Then by?")]))
A("sort_by_color", "ترتيب حسب لون الخلية", "Sort by cell colour", "رتب حسب اللون|رتب الملونة فوق|ترتيب حسب لون الخلية", "sort by color|sort by cell colour", dialog("sort"), kw="لون|color")
A("sort_custom", "ترتيب مخصص", "Custom sort", "ترتيب مخصص|رتب حسب أيام الأسبوع|رتب حسب الشهور|نافذة الترتيب", "custom sort|sort dialog|sort by weekday|sort by month name", dialog("sort"))
A("shuffle_rows", "خلط الصفوف عشوائيًا", "Shuffle rows", "اخلط الصفوف|ترتيب عشوائي|خربط الترتيب|اختيار عشوائي للترتيب", "shuffle rows|random order|randomize the list",
  steps(step("home.insertColumns", cols="{new}:{new}"), step("range.fill", range="{new}{row1}:{new}{last}", input="=RAND()"),
        step("data.sort", range="{range_plus}", header="{header}", keys=[{"column": "{new}", "order": "asc"}]), step("home.deleteColumns", cols="{new}:{new}")))
A("reverse_rows", "عكس ترتيب الصفوف", "Reverse row order", "اعكس الترتيب|اقلب الصفوف|الأخير يصير الأول", "reverse the order|flip rows|last row first",
  steps(step("home.insertColumns", cols="{new}:{new}"), step("range.fill", range="{new}{row1}:{new}{last}", input="=ROW()"),
        step("data.sort", range="{range_plus}", header="{header}", keys=[{"column": "{new}", "order": "desc"}]), step("home.deleteColumns", cols="{new}:{new}")))
A("filter_data", "تصفية (فلتر)", "Filter", "صف البيانات|صفي البيانات|صف الجدول|صفي|تصفية|فلتر|فلتره|اعرض فقط|وريني فقط|اخف الباقي|طلع لي اللي|اللي من|بس اللي|الصفوف اللي فيها", "filter|show only|filter rows where|only the|rows from", builtin("filter"), kw="فقط|only")
A("filter_on_off", "تشغيل أو إطفاء أزرار الفلتر", "Toggle filter buttons", "حط الفلتر|شغل الفلتر|أزرار التصفية|أسهم الفلتر|وقف الفلتر", "turn on filter|add filter buttons|autofilter", cmd("data.filter", {"range": "{range}"}))
A("filter_clear", "إظهار كل الصفوف (مسح الفلتر)", "Clear filter", "شيل الفلتر|الغ الفلتر|امسح التصفية|اظهر كل الصفوف|رجع كل البيانات", "clear filter|remove filter|show all rows", cmd("data.clearFilter"))
A("filter_reapply", "إعادة تطبيق الفلتر", "Reapply filter", "حدث الفلتر|اعد تطبيق التصفية", "reapply filter|refresh filter", cmd("data.reapply"))
A("filter_top", "أعلى القيم فقط", "Show top values", "اعرض أعلى 10|وريني أكبر خمسة|أعلى المبيعات فقط", "show top 10|top five only|largest values only",
  options(("أعلى {n}", "Top {n}", [step("data.filter", range="{range}"), step("data.filterBy", column="{a}", top={"count": "{n}"})]),
          ("أقل {n}", "Bottom {n}", [step("data.filter", range="{range}"), step("data.filterBy", column="{a}", top={"count": "{n}", "bottom": True})]),
          params=[column("a", "حسب أي عمود؟", "By which column?", "number"), number("n", "كم صف؟", "How many rows?", (5, 10, 20))]), ctx="number")
A("filter_above_average", "فوق المتوسط فقط", "Above average only", "اللي فوق المتوسط|أعلى من المعدل|تحت المتوسط", "above average|below average rows",
  options(("فوق المتوسط", "Above average", [step("data.filter", range="{range}"), step("data.filterBy", column="{a}", aboveAverage=True)]),
          params=[column("a", "أي عمود أرقام؟", "Which number column?", "number")]), ctx="number")
A("filter_blanks", "الصفوف الفاضية فقط", "Show blank rows only", "وريني الفاضي|اعرض الخلايا الفارغة|اللي ما انكتب", "show blanks|only empty cells|missing values",
  steps(step("data.filter", range="{range}"), step("data.filterBy", column="{a}", values=[], blanks=True), params=[column("a", "أي عمود؟", "Which column?")]))
A("filter_contains", "تصفية بنص يحتويه", "Filter by text contained", "اللي فيه كلمة|يحتوي على|اللي اسمه فيه", "contains text|rows that include",
  steps(step("data.filter", range="{range}"), step("data.filterBy", column="{a}", custom={"op": "=", "value": "*{text}*"}),
        params=[column("a", "في أي عمود؟", "In which column?"), text("text", "وش الكلمة؟", "What text?")]), ctx="text")
A("filter_between", "تصفية بين رقمين", "Filter between two numbers", "بين رقمين|من كذا إلى كذا|قيم بين", "between two values|filter range between",
  steps(step("data.filter", range="{range}"), step("data.filterBy", column="{a}", custom={"op": ">=", "value": "{n}", "op2": "<=", "value2": "{m}", "and": True}),
        params=[column("a", "أي عمود؟", "Which column?", "number"), number("n", "من كم؟", "From?"), number("m", "إلى كم؟", "To?")]), ctx="number")
A("advanced_filter", "تصفية متقدمة", "Advanced filter", "تصفية متقدمة|فلتر بمعايير|فلتر بعدة شروط", "advanced filter|criteria range", dialog("advancedFilter"))
A("slicer_add", "مقسّم طرق عرض (Slicer)", "Insert slicer", "سلايسر|مقسم|أزرار تصفية كبيرة", "slicer|add slicer|filter buttons panel", cmd("insert.slicer"))
A("slicer_clear", "مسح اختيار المقسّم", "Clear slicer", "امسح السلايسر|الغ اختيار المقسم", "clear slicer", cmd("slicer.clear"))

# ---- duplicates and blanks ----
A("remove_duplicates", "حذف التكرار", "Remove duplicates", "احذف المكرر|شيل المكرر|حذف التكرارات|المكررات|بدون تكرار|خل نسخة وحدة", "remove duplicates|delete duplicate rows|dedupe|keep unique only", builtin("dedupe"), kw="مكرر|تكرار|duplicate")
A("highlight_duplicates", "تمييز المكرر دون حذف", "Highlight duplicates", "علم المكرر|لون المكرر|ظلل المتكرر|وين التكرار|اكشف المكرر", "highlight duplicates|mark repeated values|find duplicates",
  options(("أحمر فاتح", "Light red", [step("home.conditionalFormat", range="{body:a}", rule={"type": "duplicate", "preset": "lightRedFillDarkRedText"})]),
          ("أصفر", "Yellow", [step("home.conditionalFormat", range="{body:a}", rule={"type": "duplicate", "preset": "yellowFillDarkYellowText"})]),
          params=[column("a", "المكرر في أي عمود؟", "Repeats in which column?")]))
A("highlight_unique", "تمييز القيم الفريدة", "Highlight unique values", "علم الفريد|اللي ما تكرر|ظلل القيم المميزة", "highlight unique|values that appear once",
  steps(step("home.conditionalFormat", range="{body:a}", rule={"type": "unique", "preset": "greenFillDarkGreenText"}), params=[column("a")]))
A("count_duplicates", "عدد مرات التكرار", "Count repetitions", "كم مرة تكرر|عدد التكرارات لكل قيمة|عد المكرر", "how many times repeated|count occurrences",
  formula("=COUNTIF({body$:a},{a}{r})", "عدد التكرار", "Times", params=[column("a", "نعد تكرار أي عمود؟", "Count repeats of which column?")]))
A("mark_duplicate_rows", "عمود يعلّم المكرر", "Flag duplicates in a column", "حط كلمة مكرر|عمود للمكرر|علامة جنب المكرر", "flag duplicates column|mark as duplicate",
  formula('=IF(COUNTIF({body$:a},{a}{r})>1,"مكرر","")', "الحالة", "Status", params=[column("a")]))
A("delete_blank_rows", "حذف الصفوف الفارغة", "Delete blank rows", "احذف الصفوف الفاضية|شيل الفراغات بين الصفوف|صفوف فارغة", "delete blank rows|remove empty rows", builtin("deleteBlankRows"))
A("fill_blanks_above", "تعبئة الفراغات بما فوقها", "Fill blanks with the value above", "عبي الفاضي من اللي فوق|املأ الفراغات|كرر القيمة اللي فوق", "fill blanks with value above|fill down blanks", builtin("fillBlanks"))
A("fill_blanks_zero", "تعبئة الفراغات بصفر", "Fill blanks with zero", "حط صفر في الفاضي|الفراغات أصفار|عبي الفاضي بقيمة", "fill blanks with zero|replace empty with 0", builtin("fillBlanksValue"))
A("select_blanks_help", "تحديد الخلايا الفارغة", "Select blank cells", "حدد الخلايا الفاضية|انتقال خاص|go to special", "select blank cells|go to special|select formulas", dialog("goToSpecial"))

# ---- text cleaning ----
A("trim_spaces", "إزالة المسافات الزائدة", "Trim extra spaces", "شيل المسافات الزايدة|نظف المسافات|فيه فراغات بالأسماء|احذف الفراغ قبل وبعد", "trim spaces|remove extra spaces|clean text", builtin("trim"), ctx="text")
A("clean_text", "تنظيف الرموز الخفية", "Remove hidden characters", "رموز غريبة في النص|نظف النص من الرموز|حروف خفية", "clean non printable|hidden characters|weird symbols", builtin("clean"), ctx="text")
A("normalize_arabic", "توحيد الهمزات والتاء المربوطة", "Normalise Arabic spelling", "وحد الهمزات|وحد الأسماء العربية|الالف والهمزة تخرب المطابقة", "normalize arabic|unify hamza|arabic spelling cleanup", builtin("arabicNormalize"), ctx="text")
A("text_to_number", "تحويل الأرقام النصية إلى أرقام", "Numbers stored as text to numbers", "الأرقام ما تنجمع|حول النص لرقم|مثلث أخضر|الرقم محفوظ كنص|صلح الأرقام", "numbers stored as text|convert to number|green triangle|fix numbers", cmd("formulas.convertToNumber", {"range": "{body_all}"}), ctx="text")
A("arabic_digits_to_western", "تحويل الأرقام العربية إلى إنجليزية", "Arabic digits to Western", "حول الأرقام العربية|الأرقام الهندية لإنجليزية|أرقام ٠١٢ ما تحسب", "arabic digits to english|convert hindi numerals", builtin("westernDigits"))
A("western_digits_to_arabic", "إظهار الأرقام بالعربية", "Show Arabic-Indic digits", "اعرض الأرقام بالعربي|أرقام هندية|خل الأرقام ٠١٢", "show arabic numerals|arabic indic digits format",
  steps(step("home.numberFormat", range="{body:a}", code="[$-2060000]#,##0"), params=[column("a", "أي عمود أرقام؟", "Which number column?", "number")]), ctx="number")
A("fix_dates", "تصحيح التواريخ النصية", "Fix dates stored as text", "صحح التواريخ|التاريخ ما يشتغل|التواريخ نصوص|حول النص لتاريخ|ما اقدر ارتب التواريخ", "fix dates|convert text to date|dates stored as text", builtin("fixDates"), ctx="date|text")
A("upper_case", "أحرف كبيرة", "Upper case", "حروف كبيرة|كابيتال|حولها أحرف كبيرة", "upper case|make capital letters|to uppercase", builtin("upper"), ctx="text")
A("lower_case", "أحرف صغيرة", "Lower case", "حروف صغيرة|سمول|أحرف إنجليزية صغيرة", "lower case|to lowercase", builtin("lower"), ctx="text")
A("proper_case", "أول حرف كبير", "Proper case", "أول حرف كبير|صحح حالة الأسماء الإنجليزية", "proper case|capitalize each word|title case", builtin("proper"), ctx="text")
A("find_replace", "بحث واستبدال", "Find and replace", "استبدل|بدل كلمة بكلمة|غير كل|ابدل الرمز|استبدال", "find and replace|replace all|substitute word",
  steps(step("edit.replace", what="{text}", **{"with": "{with}"}), params=[text("text", "وش تبغى تبدل؟", "Replace what?"), text("with", "وبوش تبدله؟", "With what?")]))
A("find_text", "بحث في الورقة", "Find", "دور على|ابحث عن|وين القيمة|لق لي|دور على|دور", "find|search the sheet|look for", dialog("find"))
A("delete_word", "حذف كلمة من كل الخلايا", "Remove a word everywhere", "احذف كلمة من الخلايا|شيل الرمز من كل الأرقام|امسح كلمة من الكل", "remove word from all cells|strip symbol",
  steps(step("edit.replace", what="{text}", **{"with": ""}), params=[text("text", "وش أحذف؟", "Remove what?")]))
A("spelling", "تدقيق إملائي", "Spell check", "دقق الإملاء|أخطاء إملائية|صحح الكتابة", "spell check|spelling", dialog("spelling"))

# ---- split, join, extract ----
A("split_column", "تقسيم عمود", "Split a column", "قسم العمود|افصل العمود|فرق النص|وزع النص على أعمدة|شق الخلية", "split column|text to columns|split by comma", builtin("split"), ctx="text")
A("split_names", "فصل الاسم الأول والأخير", "Split first and last name", "افصل الاسم الأول والأخير|افصل الاسم الأول عن العائلة|قسم الأسماء", "separate first and last name|split full name", builtin("split"), ctx="text")
A("merge_columns", "دمج عمودين", "Join two columns", "ادمج العمودين|ضم العمودين|اجمع نصين في خلية|ادمج الاسم الأول مع الأخير|كونكات", "combine columns|concatenate|join text with space|combine two columns|join columns into one", builtin("merge"), ctx="text")
A("add_prefix", "إضافة نص قبل القيم", "Add text before values", "حط كلمة قبل كل خلية|أضف مقدمة|أضف رمز في البداية", "add prefix|put text before each",
  formula('="{text}"&{a}{r}', "النتيجة", "Result", params=[column("a"), text("text", "وش أضيف قبلها؟", "Text to add before?")]))
A("add_suffix", "إضافة نص بعد القيم", "Add text after values", "حط كلمة بعد كل خلية|أضف لاحقة|أضف وحدة بعد الرقم", "add suffix|append text to each",
  formula('={a}{r}&"{text}"', "النتيجة", "Result", params=[column("a"), text("text", "وش أضيف بعدها؟", "Text to add after?")]))
A("extract_left", "أول حروف من النص", "First characters", "أول حرفين|خذ أول ثلاث حروف|من بداية النص", "first characters|left of text",
  formula("=LEFT({a}{r},{n})", "الأول", "First", params=[column("a"), number("n", "كم حرف؟", "How many characters?", (2, 3, 4))]), ctx="text")
A("extract_right", "آخر حروف من النص", "Last characters", "آخر أربعة أرقام|آخر حروف|من نهاية النص", "last characters|right of text|last four digits",
  formula("=RIGHT({a}{r},{n})", "الأخير", "Last", params=[column("a"), number("n", "كم حرف؟", "How many characters?", (3, 4, 6))]), ctx="text")
A("extract_first_word", "الكلمة الأولى", "First word", "خذ الكلمة الأولى|أول اسم فقط", "first word only|extract first name",
  formula('=IFERROR(LEFT(TRIM({a}{r}),FIND(" ",TRIM({a}{r}))-1),TRIM({a}{r}))', "الأول", "First word", params=[column("a")]), ctx="text")
A("extract_last_word", "الكلمة الأخيرة", "Last word", "خذ اسم العائلة|آخر كلمة", "last word|extract family name",
  formula('=TRIM(RIGHT(SUBSTITUTE(TRIM({a}{r})," ",REPT(" ",100)),100))', "الأخير", "Last word", params=[column("a")]), ctx="text")
A("extract_digits", "استخراج الأرقام من النص", "Extract the number from text", "طلع الرقم من النص|خذ الأرقام فقط|افصل الرقم عن الكلام", "extract numbers from text|digits only", builtin("digitsOnly"), ctx="text")
A("extract_email_domain", "نطاق البريد الإلكتروني", "E-mail domain", "دومين الايميل|اللي بعد علامة آت|فصل الايميل", "email domain|after the at sign",
  formula('=IFERROR(MID({a}{r},FIND("@",{a}{r})+1,200),"")', "النطاق", "Domain", params=[column("a", "عمود الإيميلات؟", "Which e-mail column?")]), ctx="text")
A("text_length", "عدد الحروف", "Length of text", "كم حرف|عدد الأحرف|طول النص", "count characters|length of text|len",
  formula("=LEN({a}{r})", "الطول", "Length", params=[column("a")]), ctx="text")
A("check_phone", "تنسيق أرقام الجوال السعودية", "Format Saudi mobile numbers", "رتب أرقام الجوال|حط 966 للجوال|صيغة الجوال الدولي", "saudi mobile format|add 966|phone numbers",
  formula('="+966"&RIGHT(SUBSTITUTE(SUBSTITUTE({a}{r}," ",""),"-",""),9)', "الجوال", "Mobile", params=[column("a", "عمود الجوال؟", "Which phone column?")]))
A("check_national_id", "فحص طول رقم الهوية", "Check ID number length", "تأكد من رقم الهوية|الهوية عشرة أرقام|أرقام هوية ناقصة", "check national id|id number length",
  formula('=IF(LEN({a}{r}&"")=10,"صحيح","راجع")', "الفحص", "Check", params=[column("a", "عمود الهوية؟", "Which ID column?")]))
A("check_iban", "فحص طول الآيبان السعودي", "Check Saudi IBAN length", "تأكد من الآيبان|ايبان ناقص|فحص الحساب البنكي", "check iban|iban length",
  formula('=IF(AND(LEFT({a}{r},2)="SA",LEN(SUBSTITUTE({a}{r}," ",""))=24),"صحيح","راجع")', "الفحص", "Check", params=[column("a", "عمود الآيبان؟", "Which IBAN column?")]))
A("check_email", "فحص صيغة البريد", "Check e-mail shape", "تأكد من الإيميلات|ايميل غلط", "validate email|check emails",
  formula('=IF(ISNUMBER(SEARCH("?@?*.?*",{a}{r})),"صحيح","راجع")', "الفحص", "Check", params=[column("a", "عمود الإيميلات؟", "Which e-mail column?")]))

# ---- arranging ----
A("transpose_data", "تبديل الصفوف بالأعمدة", "Transpose", "اقلب الجدول|حول الصفوف أعمدة|تبديل الصفوف والأعمدة|ترانسبوز", "transpose|swap rows and columns", builtin("transpose"))
A("flash_fill", "التعبئة السريعة بالنمط", "Flash fill", "تعبئة سريعة|عبي على نفس النمط|كمل النمط|فلاش فل", "flash fill|fill by example|continue the pattern", cmd("data.flashFill", {"range": "{sel}"}))
A("unique_list", "قائمة بالقيم بدون تكرار", "List of unique values", "قائمة فريدة|طلع القيم بدون تكرار|الأسماء بدون تكرار", "unique list|distinct values",
  formula("=UNIQUE({body:a})", "بدون تكرار", "Unique", place="cell", params=[column("a")]))
A("sorted_unique_list", "قائمة فريدة مرتبة", "Sorted unique list", "قائمة فريدة مرتبة|القيم بدون تكرار مرتبة", "sorted unique list",
  formula("=SORT(UNIQUE({body:a}))", "مرتبة", "Sorted unique", place="cell", params=[column("a")]))
A("stack_columns", "تكديس عمودين في عمود واحد", "Stack two columns", "حط العمودين تحت بعض|كدس الأعمدة", "stack columns|append one column under another",
  formula("=VSTACK({body:a},{body:b})", "الكل", "All", place="cell", params=[column("a"), column("b", "والثاني؟", "And the second?")]))
A("compare_lists", "مقارنة قائمتين", "Compare two lists", "قارن القائمتين|اللي موجود هنا وما هو هناك|قارن عمودين|الفرق بين العمودين", "compare two columns|compare lists|find missing items",
  formula('=IF(COUNTIF({body$:b},{a}{r})>0,"موجود","ناقص")', "المقارنة", "Compare", params=[column("a", "أي قائمة أفحص؟", "Which list to check?"), column("b", "ومقابل أي عمود؟", "Against which column?")]))
A("compare_rows", "هل الخليتان متطابقتان", "Compare cell by cell", "هل العمودين متطابقين|قارن صف بصف", "compare row by row|are they equal",
  formula('=IF({a}{r}={b}{r},"مطابق","مختلف")', "المطابقة", "Match", params=[column("a"), column("b", "مع أي عمود؟", "With which column?")]))
A("consolidate", "دمج أوراق أو نطاقات", "Consolidate", "ادمج الأوراق|اجمع من عدة أوراق|دمج الفروع|كونسوليديت", "consolidate|merge sheets|combine ranges",
  guide("افتح تبويب «بيانات» ثم «دمج»|أضف نطاق كل ورقة|اختر «جمع» وعلّم «الصف العلوي» و«العمود الأيمن»", "Data tab: Consolidate|Add the range of each sheet|Choose Sum and tick the labels"))
A("import_csv", "استيراد ملف CSV", "Import a CSV file", "استورد ملف|افتح csv|جيب البيانات من ملف نصي", "import csv|from text file|get data", cmd("data.getData"))
A("data_from_range", "نسخ الجدول إلى ورقة جديدة", "Copy table to a new sheet", "انسخ الجدول لورقة جديدة|خذ نسخة من البيانات", "copy table to new sheet|from table range", cmd("data.fromTableRange", {"range": "{range}"}))
