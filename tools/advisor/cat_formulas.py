"""Totals, lookups, conditions, maths, dates, money and business formulas."""
from catalogue_base import *

NUM = lambda n="a", ar="أي عمود أرقام؟", en="Which number column?": column(n, ar, en, "number")
DAT = lambda n="a", ar="أي عمود تاريخ؟", en="Which date column?": column(n, ar, en, "date")


def total(ident, ar, en, say, say_en, fn, hdr_ar, hdr_en):
    A(ident, ar, en, say, say_en, formula("=%s({body:a})" % fn, hdr_ar, hdr_en, place="total", params=[NUM()]), ctx="number")


# ---- totals and statistics ----
A("totals_row", "صف المجاميع", "Totals row", "حط صف المجموع|أضف صف المجموع|صف المجموع|مجموع كل الأعمدة|سطر إجمالي|اجمع الأعمدة", "totals row|sum all columns|add total line", builtin("totals"), ctx="number")
total("sum_column", "جمع عمود", "Sum a column", "اجمع العمود|كم المجموع|إجمالي المبالغ|حساب المجموع|جمع لي الأرقام", "sum this column|total these numbers|add up", "SUM", "المجموع", "Total")
total("average_column", "متوسط عمود", "Average a column", "المتوسط|كم المعدل|متوسط العمود", "average|mean of the column", "AVERAGE", "المتوسط", "Average")
total("max_column", "أكبر قيمة", "Largest value", "أكبر رقم|أعلى قيمة|كم الأعلى", "maximum|largest value|highest number", "MAX", "الأكبر", "Largest")
total("min_column", "أصغر قيمة", "Smallest value", "أصغر رقم|أقل قيمة|كم الأدنى", "minimum|smallest value|lowest number", "MIN", "الأصغر", "Smallest")
total("count_numbers", "عدد الأرقام", "Count numbers", "كم رقم|عد الأرقام|عدد القيم الرقمية", "count numbers|how many values", "COUNT", "العدد", "Count")
total("count_filled", "عدد الخلايا المعبأة", "Count filled cells", "كم خلية معبأة|عدد الصفوف|كم واحد في القائمة", "count entries|counta|how many rows", "COUNTA", "العدد", "Count")
total("count_blank", "عدد الفراغات", "Count blanks", "كم خلية فاضية|عدد الفراغات|كم ناقص", "count blank cells|how many missing", "COUNTBLANK", "الفارغ", "Blank")
total("median_column", "الوسيط", "Median", "الوسيط|القيمة الوسطى", "median|middle value", "MEDIAN", "الوسيط", "Median")
total("mode_column", "القيمة الأكثر تكرارًا", "Most frequent number", "المنوال|الرقم الأكثر تكرار", "mode|most common value", "MODE", "المنوال", "Mode")
total("stdev_column", "الانحراف المعياري", "Standard deviation", "الانحراف المعياري|تشتت الأرقام", "standard deviation|stdev|spread", "STDEV.S", "الانحراف", "Std dev")
total("variance_column", "التباين", "Variance", "التباين|احسب التباين", "variance", "VAR.S", "التباين", "Variance")
total("product_column", "حاصل الضرب", "Product", "اضرب كل الأرقام|حاصل ضرب العمود", "multiply all|product of column", "PRODUCT", "الضرب", "Product")
A("sum_visible", "مجموع الظاهر فقط (مع الفلتر)", "Sum visible rows only", "اجمع الظاهر فقط|مجموع بعد الفلتر|تجاهل المخفي", "sum visible only|subtotal filtered rows",
  formula("=SUBTOTAL(109,{body:a})", "مجموع الظاهر", "Visible total", place="total", params=[NUM()]), ctx="number")
A("sum_ignore_errors", "مجموع مع تجاهل الأخطاء", "Sum ignoring errors", "اجمع وتجاهل الأخطاء|المجموع يطلع خطأ", "sum ignoring errors|total with errors",
  formula("=AGGREGATE(9,6,{body:a})", "المجموع", "Total", place="total", params=[NUM()]), ctx="number")
A("largest_nth", "ثاني أو ثالث أكبر قيمة", "Nth largest value", "ثاني أكبر|ثالث أعلى رقم", "second largest|nth largest",
  formula("=LARGE({body:a},{n})", "الترتيب", "Nth largest", place="total", params=[NUM(), number("n", "رقم الترتيب؟", "Which place?", (2, 3, 5))]), ctx="number")
A("smallest_nth", "ثاني أو ثالث أصغر قيمة", "Nth smallest value", "ثاني أصغر|ثالث أقل رقم", "second smallest|nth smallest",
  formula("=SMALL({body:a},{n})", "الترتيب", "Nth smallest", place="total", params=[NUM(), number("n", "رقم الترتيب؟", "Which place?", (2, 3, 5))]), ctx="number")
A("count_unique", "عدد القيم المختلفة", "Count distinct values", "كم عميل مختلف|عدد القيم الفريدة|كم نوع", "count unique|distinct count",
  formula('=COUNTA(UNIQUE({body:a}))', "المختلف", "Distinct", place="total", params=[column("a")]))
A("frequency_bins", "التوزيع التكراري", "Frequency distribution", "توزيع تكراري|كم قيمة في كل فئة|هيستوجرام أرقام", "frequency distribution|bins count", dialog("analysisToolPak"), ctx="number")
A("descriptive_stats", "الإحصاء الوصفي", "Descriptive statistics", "إحصاء وصفي|ملخص إحصائي|تحليل إحصائي", "descriptive statistics|statistical summary", cmd("data.analysisToolPak", {"tool": "descriptive", "input": "{body_all}"}), ctx="number")
A("correlation", "معامل الارتباط", "Correlation", "الارتباط بين عمودين|هل فيه علاقة بين", "correlation between columns",
  formula("=CORREL({body:a},{body:b})", "الارتباط", "Correlation", place="cell", params=[NUM("a", "العمود الأول؟", "First column?"), NUM("b", "العمود الثاني؟", "Second column?")]), ctx="number")

# ---- conditional totals ----
A("sumif", "جمع بشرط", "Sum with a condition", "اجمع بشرط|مجموع حسب|سوميف|اجمع مبيعات فلان|كم إجمالي", "sumif|sum if|total for one item",
  formula('=SUMIFS({body:b},{body:a},"{text}")', "مجموع {text}", "Total {text}", place="cell",
          params=[column("a", "الشرط في أي عمود؟", "Condition column?"), text("text", "القيمة المطلوبة؟", "Which value?"), NUM("b", "أجمع أي عمود؟", "Sum which column?")]))
A("countif", "عد بشرط", "Count with a condition", "كم صف فيه|عد بشرط|كاونت إف|كم مرة ظهر", "countif|count rows that match|how many times appears|how many are|count the ones that are",
  formula('=COUNTIFS({body:a},"{text}")', "عدد {text}", "Count {text}", place="cell", params=[column("a"), text("text", "أي قيمة؟", "Which value?")]))
A("averageif", "متوسط بشرط", "Average with a condition", "متوسط حسب|معدل بشرط", "averageif|average for one item",
  formula('=AVERAGEIFS({body:b},{body:a},"{text}")', "متوسط {text}", "Average {text}", place="cell",
          params=[column("a", "الشرط في أي عمود؟", "Condition column?"), text("text", "القيمة؟", "Which value?"), NUM("b", "متوسط أي عمود؟", "Average which column?")]))
A("maxif", "أكبر قيمة بشرط", "Maximum with a condition", "أعلى مبيعة لفلان|أكبر قيمة حسب", "maxifs|largest for item",
  formula('=MAXIFS({body:b},{body:a},"{text}")', "أكبر {text}", "Max {text}", place="cell", params=[column("a"), text("text", "القيمة؟", "Which value?"), NUM("b")]))
A("minif", "أصغر قيمة بشرط", "Minimum with a condition", "أقل قيمة حسب|أدنى سعر لفلان", "minifs|smallest for item",
  formula('=MINIFS({body:b},{body:a},"{text}")', "أقل {text}", "Min {text}", place="cell", params=[column("a"), text("text", "القيمة؟", "Which value?"), NUM("b")]))
A("sum_by_month", "مجموع شهر معين", "Total for one month", "مجموع شهر|مبيعات شهر|إجمالي يناير", "sum for a month|monthly total",
  formula('=SUMPRODUCT((MONTH({body:a})={n})*{body:b})', "مجموع شهر {n}", "Month {n} total", place="cell",
          params=[DAT("a"), number("n", "أي شهر (1-12)؟", "Which month (1-12)?", (1, 2, 3)), NUM("b")]), ctx="date")
A("sum_by_year", "مجموع سنة", "Total for one year", "مجموع السنة|مبيعات 2026", "sum for a year|yearly total",
  formula('=SUMPRODUCT((YEAR({body:a})={n})*{body:b})', "مجموع {n}", "{n} total", place="cell", params=[DAT("a"), number("n", "أي سنة؟", "Which year?", (2025, 2026)), NUM("b")]), ctx="date")
A("sum_between_dates", "مجموع بين تاريخين", "Total between two dates", "مجموع بين تاريخين|من تاريخ إلى تاريخ كم", "sum between dates",
  formula('=SUMIFS({body:b},{body:a},">="&DATEVALUE("{text}"),{body:a},"<="&DATEVALUE("{with}"))', "مجموع الفترة", "Period total", place="cell",
          params=[DAT("a"), text("text", "من تاريخ (2026-01-01)؟", "From (2026-01-01)?"), text("with", "إلى تاريخ؟", "To?"), NUM("b")]), ctx="date")

# ---- summaries ----
A("summary_by_group", "ملخص حسب مجموعة", "Summarise by group", "لخص المبيعات حسب المدينة|مجموع لكل|إجمالي لكل|لخص حسب|كم لكل", "summarise sales by city|total per|sum by category|group totals", builtin("summary"), kw="حسب|لكل|per")
A("pivot_table", "جدول محوري", "Pivot table", "جدول محوري|بيفوت|تقرير ملخص|لخص لي البيانات", "pivot table|create pivot|summarize data", builtin("pivot"))
A("pivot_dialog", "بناء جدول محوري يدويًا", "Build a pivot table by hand", "افتح نافذة الجدول المحوري|أبغى أختار الحقول بنفسي", "pivot dialog|choose pivot fields", cmd("insert.pivotTable"))
A("pivot_recommended", "جداول محورية مقترحة", "Recommended pivot tables", "اقترح علي ملخص|وش الملخصات الممكنة", "recommended pivottables|suggest a summary", cmd("insert.recommendedPivotTables"))
A("pivot_refresh", "تحديث الجداول المحورية", "Refresh pivot tables", "حدث الجدول المحوري|التقرير ما تحدث|ريفرش", "refresh pivot|refresh all|update summary", cmd("data.refreshAll"))
A("pivot_group_month", "تجميع المحوري بالشهور", "Group pivot by months", "جمع التواريخ بالشهر في المحوري|مبيعات كل شهر في التقرير", "group pivot by month",
  cmd("pivot.group", {"field": "{text}", "by": "months"}, params=[text("text", "اسم حقل التاريخ؟", "Date field name?")]), ctx="date")
A("pivot_group_year", "تجميع المحوري بالسنوات", "Group pivot by years", "جمع بالسنة في المحوري", "group pivot by year",
  cmd("pivot.group", {"field": "{text}", "by": "years"}, params=[text("text", "اسم حقل التاريخ؟", "Date field name?")]), ctx="date")
A("pivot_percent", "نسب مئوية في المحوري", "Show pivot values as percent", "النسبة من الإجمالي في المحوري|اعرض المحوري بالنسب", "pivot percent of total",
  cmd("pivot.valueSettings", {"index": 0, "showAs": "percentOfGrandTotal"}))
A("pivot_chart", "رسم بياني للمحوري", "Pivot chart", "رسم للجدول المحوري|مخطط التقرير", "pivot chart", cmd("insert.pivotChart"))
A("pivot_layout_tabular", "عرض المحوري كجدول عادي", "Tabular pivot layout", "شكل المحوري جدول عادي|تخطيط جدولي", "tabular layout", cmd("pivot.reportLayout", {"layout": "tabular"}))
A("pivot_no_totals", "إخفاء الإجمالي الكلي في المحوري", "Hide pivot grand totals", "شيل الإجمالي الكلي من المحوري", "remove grand totals", cmd("pivot.grandTotals", {"mode": "off"}))
A("pivot_delete", "حذف الجدول المحوري", "Delete pivot table", "احذف الجدول المحوري|امسح التقرير", "delete pivot table", cmd("pivot.delete"))
A("subtotals", "مجاميع فرعية تحت كل مجموعة", "Subtotals under each group", "مجاميع فرعية|مجموع تحت كل مدينة|إجمالي تحت كل قسم", "subtotals|total under each group", builtin("subtotals"))
A("subtotal_dialog", "نافذة المجاميع الفرعية", "Subtotal dialog", "نافذة الإجمالي الفرعي", "subtotal dialog", dialog("subtotal"))
A("add_column_totals", "مجاميع تلقائية تحت المحدد", "Quick totals under the selection", "جمع تلقائي|أوتو سم|مجموع سريع", "autosum|quick total|alt equals", cmd("formulas.autoSum", {"range": "{sel}"}), ctx="number")
A("running_total", "مجموع تراكمي", "Running total", "مجموع تراكمي|رصيد متحرك|إجمالي متراكم", "running total|cumulative sum",
  formula("=SUM(${a}${row1}:{a}{r})", "التراكمي", "Running total", params=[NUM()]), ctx="number")
A("percent_of_total", "النسبة من الإجمالي", "Percent of total", "كم يمثل من الإجمالي|النسبة من المجموع|حصة كل واحد|نسبة كل بند من الإجمالي|كم نسبته من الإجمالي", "percent of total|share of total",
  formula("=IFERROR({a}{r}/SUM({body$:a}),0)", "النسبة", "Share", params=[NUM()], fmt="0.0%"), ctx="number")
A("percent_change", "نسبة التغير بين عمودين", "Percent change", "نسبة النمو|نسبة التغير|كم زادت المبيعات", "percent change|growth rate",
  formula('=IFERROR(({b}{r}-{a}{r})/{a}{r},"")', "التغير", "Change", params=[NUM("a", "العمود القديم؟", "Old values?"), NUM("b", "العمود الجديد؟", "New values?")], fmt="0.0%"), ctx="number")
A("change_from_previous", "الفرق عن الصف السابق", "Change from the row above", "الفرق عن اللي قبله|كم زاد عن الشهر الماضي", "difference from previous|month over month",
  formula('=IFERROR({a}{r}-{a}{r-1},"")', "الفرق", "Difference", params=[NUM()]), ctx="number")
A("increase_percent", "زيادة بنسبة", "Increase by a percent", "زد 15%|ارفع الأسعار بنسبة|زيادة نسبة", "increase by percent|raise prices",
  formula("={a}{r}*(1+{n}/100)", "بعد الزيادة", "Increased", params=[NUM(), number("n", "كم النسبة %؟", "What percent?", (5, 10, 15))]), ctx="number")
A("discount_percent", "خصم بنسبة", "Discount by a percent", "خصم 10%|نزل الأسعار بنسبة|بعد الخصم", "discount|reduce by percent",
  formula("={a}{r}*(1-{n}/100)", "بعد الخصم", "Discounted", params=[NUM(), number("n", "كم الخصم %؟", "Discount percent?", (5, 10, 20))]), ctx="number")
A("percentage_of", "نسبة عمود من عمود", "One column as percent of another", "احسب النسبة المئوية|كم النسبة|نسبة التحصيل|المحقق من المستهدف", "percentage|ratio of two columns|achieved of target",
  formula('=IFERROR({a}{r}/{b}{r},"")', "النسبة", "Percent", params=[NUM("a", "الجزء (البسط)؟", "The part?"), NUM("b", "الكل (المقام)؟", "The whole?")], fmt="0%"), ctx="number")

# ---- VAT and money ----
A("vat_add", "إضافة ضريبة 15%", "Add 15% VAT", "أضف الضريبة|السعر مع الضريبة|شامل القيمة المضافة", "add vat|price with tax|including vat",
  formula("=ROUND({a}{r}*1.15,2)", "شامل الضريبة", "With VAT", params=[NUM()], fmt="#,##0.00"), ctx="number")
A("vat_amount", "قيمة ضريبة 15%", "VAT amount", "كم الضريبة|احسب ضريبة القيمة المضافة|قيمة الضريبة", "vat amount|calculate vat|tax value",
  formula("=ROUND({a}{r}*0.15,2)", "الضريبة", "VAT", params=[NUM()], fmt="#,##0.00"), ctx="number")
A("vat_remove", "استخراج السعر قبل الضريبة", "Price before VAT", "السعر قبل الضريبة|شيل الضريبة من السعر|استخرج الأصل من الشامل", "remove vat|price before tax|net of vat",
  formula("=ROUND({a}{r}/1.15,2)", "قبل الضريبة", "Net", params=[NUM()], fmt="#,##0.00"), ctx="number")
A("vat_included_part", "الضريبة الداخلة في السعر", "VAT inside a gross price", "كم الضريبة من المبلغ الشامل", "vat included in price",
  formula("=ROUND({a}{r}*15/115,2)", "منها ضريبة", "VAT inside", params=[NUM()], fmt="#,##0.00"), ctx="number")
A("qty_times_price", "الإجمالي = الكمية × السعر", "Line total: quantity × price", "اضرب الكمية في السعر|احسب إجمالي السطر|ضرب عمودين", "multiply quantity by price|line total|multiply two columns",
  formula("={a}{r}*{b}{r}", "الإجمالي", "Total", params=[NUM("a", "عمود الكمية؟", "Quantity column?"), NUM("b", "عمود السعر؟", "Price column?")]), ctx="number")
A("sumproduct", "مجموع الكمية × السعر", "Sum of products", "مجموع حاصل الضرب|المتوسط المرجح للقيمة", "sumproduct",
  formula("=SUMPRODUCT({body:a},{body:b})", "إجمالي الضرب", "Sum product", place="cell", params=[NUM("a", "العمود الأول؟", "First column?"), NUM("b", "العمود الثاني؟", "Second column?")]), ctx="number")
A("weighted_average", "المتوسط المرجّح", "Weighted average", "متوسط مرجح|متوسط السعر المرجح", "weighted average",
  formula("=SUMPRODUCT({body:a},{body:b})/SUM({body:b})", "المتوسط المرجح", "Weighted average", place="cell", params=[NUM("a", "عمود القيم؟", "Values?"), NUM("b", "عمود الأوزان؟", "Weights?")]), ctx="number")
A("add_columns", "جمع عمودين", "Add two columns", "اجمع عمودين في كل صف|زائد عمود", "add two columns",
  formula("={a}{r}+{b}{r}", "المجموع", "Sum", params=[NUM("a", "العمود الأول؟", "First?"), NUM("b", "العمود الثاني؟", "Second?")]), ctx="number")
A("subtract_columns", "طرح عمودين", "Subtract two columns", "اطرح عمود من عمود|الفرق بين العمودين|المتبقي|صافي الربح", "subtract columns|difference|remaining balance|net",
  formula("={a}{r}-{b}{r}", "الفرق", "Difference", params=[NUM("a", "اطرح من أي عمود؟", "From which?"), NUM("b", "وأي عمود أطرحه؟", "Subtract which?")]), ctx="number")
A("divide_columns", "قسمة عمود على عمود", "Divide two columns", "اقسم عمود على عمود|متوسط السعر للوحدة", "divide columns|unit price",
  formula('=IFERROR({a}{r}/{b}{r},"")', "الناتج", "Result", params=[NUM("a", "المقسوم؟", "Dividend?"), NUM("b", "المقسوم عليه؟", "Divisor?")]), ctx="number")
A("profit_margin", "هامش الربح", "Profit margin", "هامش الربح|نسبة الربح|احسب الربحية", "profit margin|margin percent",
  formula('=IFERROR(({a}{r}-{b}{r})/{a}{r},"")', "هامش الربح", "Margin", params=[NUM("a", "عمود سعر البيع؟", "Sales price?"), NUM("b", "عمود التكلفة؟", "Cost?")], fmt="0.0%"), ctx="number")
A("markup", "نسبة الزيادة على التكلفة", "Markup on cost", "نسبة الإضافة على التكلفة|مارك أب", "markup|markup on cost",
  formula('=IFERROR(({a}{r}-{b}{r})/{b}{r},"")', "نسبة الإضافة", "Markup", params=[NUM("a", "سعر البيع؟", "Price?"), NUM("b", "التكلفة؟", "Cost?")], fmt="0.0%"), ctx="number")
A("loan_payment", "القسط الشهري لقرض", "Loan monthly payment", "احسب القسط|قسط القرض الشهري|تمويل بنكي", "loan payment|monthly installment|pmt",
  formula("=ROUND(PMT({n}/1200,{m},-{amount}),2)", "القسط الشهري", "Monthly payment", place="cell",
          params=[number("amount", "مبلغ القرض؟", "Loan amount?"), number("n", "الفائدة السنوية %؟", "Yearly rate %?", (3, 5, 7)), number("m", "عدد الأشهر؟", "Months?", (12, 36, 60))]))
A("compound_interest", "القيمة المستقبلية بالربح المركب", "Compound growth", "الربح المركب|كم يصير المبلغ بعد سنوات|القيمة المستقبلية", "compound interest|future value",
  formula("=ROUND({amount}*(1+{n}/100)^{m},2)", "القيمة المستقبلية", "Future value", place="cell",
          params=[number("amount", "المبلغ؟", "Amount?"), number("n", "العائد السنوي %؟", "Yearly return %?", (3, 5, 8)), number("m", "كم سنة؟", "Years?", (3, 5, 10))]))
A("currency_convert", "تحويل عملة بسعر صرف", "Convert currency at a rate", "حول من دولار لريال|تحويل العملة|اضرب بسعر الصرف", "currency conversion|convert dollars to riyals|exchange rate",
  formula("=ROUND({a}{r}*{n},2)", "بعد التحويل", "Converted", params=[NUM(), number("n", "سعر الصرف؟", "Rate?", (3.75, 4.1, 10.2))], fmt="#,##0.00"), ctx="number")
A("gratuity", "مكافأة نهاية الخدمة (تقديرية)", "End of service estimate", "مكافأة نهاية الخدمة|حساب نهاية الخدمة|مستحقات ترك العمل", "end of service|gratuity",
  formula("=ROUND(MIN({b}{r},5)*{a}{r}/2+MAX({b}{r}-5,0)*{a}{r},2)", "نهاية الخدمة", "End of service", params=[NUM("a", "عمود الراتب الأخير؟", "Last salary?"), NUM("b", "عمود سنوات الخدمة؟", "Years of service?")], fmt="#,##0.00"), ctx="number")
A("gosi_employee", "حصة الموظف في التأمينات (تقديرية)", "GOSI employee share estimate", "التأمينات الاجتماعية|خصم التأمينات من الراتب", "gosi deduction|social insurance",
  formula("=ROUND(MIN({a}{r},45000)*{n}/100,2)", "التأمينات", "GOSI", params=[NUM("a", "عمود الأساسي مع السكن؟", "Basic plus housing?"), number("n", "نسبة الخصم %؟", "Rate %?", (9.75, 10.25))], fmt="#,##0.00"), ctx="number")
A("overtime", "أجر العمل الإضافي", "Overtime pay", "حساب الأوفر تايم|أجر الساعات الإضافية", "overtime pay",
  formula("=ROUND({a}{r}/240*1.5*{b}{r},2)", "الإضافي", "Overtime", params=[NUM("a", "عمود الراتب الأساسي؟", "Basic salary?"), NUM("b", "عمود الساعات الإضافية؟", "Overtime hours?")], fmt="#,##0.00"), ctx="number")
A("leave_balance_value", "قيمة رصيد الإجازة", "Value of leave balance", "قيمة أيام الإجازة|تعويض رصيد الإجازات", "leave balance value",
  formula("=ROUND({a}{r}/30*{b}{r},2)", "قيمة الإجازة", "Leave value", params=[NUM("a", "عمود الراتب؟", "Salary?"), NUM("b", "عمود الأيام؟", "Days?")], fmt="#,##0.00"), ctx="number")

# ---- rounding and maths ----
def one(ident, ar, en, say, say_en, f, h_ar, h_en, extra=(), fmt=None):
    A(ident, ar, en, say, say_en, formula(f, h_ar, h_en, params=[NUM()] + list(extra), fmt=fmt), ctx="number")


one("round_numbers", "تقريب الأرقام", "Round", "قرب الأرقام|تقريب|خانتين بعد الفاصلة بالقيمة", "round numbers|round to two decimals", "=ROUND({a}{r},{n})", "مقرب", "Rounded",
    [number("n", "لكم خانة عشرية؟", "How many decimals?", (0, 1, 2))])
one("round_up", "تقريب للأعلى", "Round up", "قرب لفوق|تقريب للأعلى", "round up|ceiling", "=ROUNDUP({a}{r},0)", "لفوق", "Up")
one("round_down", "تقريب للأسفل", "Round down", "قرب لتحت|شيل الكسور", "round down|floor|drop decimals", "=ROUNDDOWN({a}{r},0)", "لتحت", "Down")
one("round_nearest", "تقريب لأقرب خمسة أو عشرة", "Round to a multiple", "قرب لأقرب 5|لأقرب عشرة|لأقرب نص ريال", "round to nearest 5|mround", "=MROUND({a}{r},{n})", "مقرب", "Rounded",
    [number("n", "لأقرب كم؟", "Nearest what?", (5, 10, 0.5))])
one("integer_part", "الجزء الصحيح", "Integer part", "خذ الرقم الصحيح|بدون كسور", "integer part|int", "=INT({a}{r})", "صحيح", "Integer")
one("absolute_value", "القيمة المطلقة", "Absolute value", "شيل السالب|خل الأرقام موجبة|القيمة المطلقة", "absolute value|make positive", "=ABS({a}{r})", "مطلق", "Absolute")
one("negate_values", "عكس إشارة الأرقام", "Flip the sign", "خل الأرقام سالبة|اعكس الإشارة|اضرب في سالب واحد", "negate|make negative|flip sign", "=-{a}{r}", "المعكوس", "Negated")
one("multiply_constant", "ضرب عمود برقم", "Multiply by a number", "اضرب العمود في|دبل الأرقام|اضرب بمعامل", "multiply column by|times a number", "={a}{r}*{n}", "الناتج", "Result", [number("n", "أضرب في كم؟", "Times what?", (2, 10, 1000))])
one("divide_constant", "قسمة عمود على رقم", "Divide by a number", "اقسم العمود على|حول للآلاف", "divide column by|in thousands", "={a}{r}/{n}", "الناتج", "Result", [number("n", "أقسم على كم؟", "Divide by?", (2, 12, 1000))])
one("add_constant", "إضافة رقم ثابت", "Add a fixed number", "زد على كل رقم|أضف مبلغ ثابت", "add fixed amount", "={a}{r}+{n}", "الناتج", "Result", [number("n", "أضيف كم؟", "Add what?", (100, 500))])
one("square_root", "الجذر التربيعي", "Square root", "الجذر|جذر تربيعي", "square root|sqrt", "=SQRT({a}{r})", "الجذر", "Root")
one("power_number", "رفع لأس", "Raise to a power", "تربيع|أس|مربع الرقم", "power|squared", "={a}{r}^{n}", "الأس", "Power", [number("n", "الأس؟", "Exponent?", (2, 3))])
one("remainder", "باقي القسمة", "Remainder", "باقي القسمة|المود", "remainder|modulo", "=MOD({a}{r},{n})", "الباقي", "Remainder", [number("n", "على كم؟", "Divisor?", (2, 7, 12))])
one("rank_values", "ترتيب المراكز", "Rank", "المراكز|ترتيب الطلاب|من الأول|رتبهم بأرقام", "rank|ranking|who is first", "=RANK({a}{r},{body$:a})", "المركز", "Rank")
one("rank_ascending", "المركز الأول للأقل", "Rank lowest first", "المركز للأقل|أسرع وقت الأول", "rank ascending", "=RANK({a}{r},{body$:a},1)", "المركز", "Rank")
one("z_score", "الدرجة المعيارية", "Z score", "الدرجة المعيارية|كم يبعد عن المتوسط", "z score|standardize", "=IFERROR(({a}{r}-AVERAGE({body$:a}))/STDEV.S({body$:a}),\"\")", "معياري", "Z", fmt="0.00")
one("difference_from_average", "الفرق عن المتوسط", "Difference from average", "فوق أو تحت المتوسط بكم", "difference from average", "={a}{r}-AVERAGE({body$:a})", "عن المتوسط", "vs average")
one("scale_percent_of_max", "النسبة من أعلى قيمة", "Percent of the highest", "النسبة من الأعلى|مقارنة بالأفضل", "percent of max", "=IFERROR({a}{r}/MAX({body$:a}),0)", "من الأعلى", "Of max", fmt="0%")
A("amount_in_words", "المبلغ بالحروف (تفقيط)", "Amount in words", "تفقيط|المبلغ كتابة|اكتب الرقم بالحروف|فقط لا غير", "amount in words|number to words|spell the amount",
  builtin("tafqit"), ctx="number")

# ---- random and series ----
A("random_number", "أرقام عشوائية", "Random numbers", "أرقام عشوائية|رقم عشوائي بين|عبي أرقام تجريبية", "random numbers|random between",
  cmd("range.fill", {"range": "{sel}", "input": "=RANDBETWEEN({n},{m})"}, params=[number("n", "من كم؟", "From?", (1, 100)), number("m", "إلى كم؟", "To?", (10, 100, 1000))]))
A("random_pick", "اختيار فائز عشوائي", "Pick a random winner", "اختر واحد عشوائي|سحب على فائز|قرعة", "random pick|raffle winner|choose randomly",
  formula("=INDEX({body:a},RANDBETWEEN(1,ROWS({body:a})))", "الفائز", "Winner", place="cell", params=[column("a", "أسحب من أي عمود؟", "Pick from which column?")]))
A("serial_numbers", "ترقيم الصفوف", "Number the rows", "رقم الصفوف|مسلسل|ترقيم تلقائي|حط أرقام من 1", "number the rows|serial numbers|row numbering", builtin("serial"))
A("fill_series", "تعبئة سلسلة", "Fill a series", "تعبئة تسلسل|عبي سلسلة أرقام|كمل الأرقام|عبي تواريخ|تواريخ متتالية", "fill series|autofill numbers",
  options(("بزيادة 1", "Step 1", [step("edit.fillSeries", range="{sel}", type="linear", step=1)]),
          ("أيام", "Days", [step("edit.fillSeries", range="{sel}", type="date", dateUnit="day")]),
          ("شهور", "Months", [step("edit.fillSeries", range="{sel}", type="date", dateUnit="month")])))
A("fill_weekdays", "تعبئة أيام العمل", "Fill weekdays", "عبي أيام العمل فقط|تواريخ بدون الإجازة", "fill weekdays", cmd("edit.fillSeries", {"range": "{sel}", "type": "date", "dateUnit": "weekday"}), ctx="date")
A("fill_down", "تعبئة لأسفل", "Fill down", "عبي لتحت|انسخ الصيغة لتحت|كرر لأسفل", "fill down|copy formula down", cmd("edit.fillDown", {"range": "{sel}"}))
A("fill_right", "تعبئة لليمين", "Fill right", "عبي بالعرض|انسخ للجنب", "fill right|copy across", cmd("edit.fillRight", {"range": "{sel}"}))

# ---- lookups and conditions ----
A("lookup_value", "جلب بيانات من جدول آخر", "Look up a value", "دالة البحث|معادلة البحث|ابحث عن قيمة وهات اللي يقابلها|جيب السعر من الجدول الثاني|فلوكاب|بحث وجلب|طابق الأرقام مع الجدول الثاني|ربط جدولين", "vlookup|xlookup|look up from another table|match and pull|look up a value", builtin("find"))
A("if_condition", "شرط إذا", "IF condition", "معادلة إذا|لو أكبر من اكتب|ناجح أو راسب", "if formula|if greater then|pass or fail",
  formula('=IF({a}{r}>={n},"{text}","{with}")', "النتيجة", "Result",
          params=[NUM(), number("n", "الحد؟", "Threshold?", (50, 60, 1000)), text("text", "لو تحقق أكتب؟", "If met, write?", ("ناجح", "نعم")), text("with", "ولو ما تحقق؟", "Otherwise?", ("راسب", "لا"))]), ctx="number")
A("grade_letter", "تقدير الدرجات", "Letter grades", "التقديرات|ممتاز جيد جدا|حول الدرجات لتقدير", "letter grades|grade students",
  formula('=IFS({a}{r}>=90,"ممتاز",{a}{r}>=80,"جيد جدًا",{a}{r}>=70,"جيد",{a}{r}>=60,"مقبول",TRUE,"راسب")', "التقدير", "Grade", params=[NUM("a", "عمود الدرجات؟", "Scores column?")]), ctx="number")
A("tier_classify", "تصنيف حسب شرائح", "Classify into tiers", "صنف المبيعات|عالي متوسط منخفض|شرائح", "classify high medium low|tiers",
  formula('=IFS({a}{r}>={n},"عالي",{a}{r}>={m},"متوسط",TRUE,"منخفض")', "التصنيف", "Tier", params=[NUM(), number("n", "العالي من كم؟", "High from?"), number("m", "المتوسط من كم؟", "Medium from?")]), ctx="number")
A("handle_errors", "إخفاء أخطاء الصيغ", "Hide formula errors", "شيل #N/A|أخطاء القسمة على صفر|اخف الخطأ|iferror", "iferror|hide errors|fix #div/0", builtin("wrapErrors"))
A("blank_if_empty", "فاضي إذا المصدر فاضي", "Blank when the source is blank", "لا تحسب الفاضي|خلها فاضية إذا ما فيه", "blank if empty",
  formula('=IF({a}{r}="","",{a}{r})', "نسخة", "Copy", params=[column("a")]))
A("and_condition", "تحقق شرطين معًا", "Two conditions together", "شرطين مع بعض|لو أكبر من وأصغر من", "and condition|both conditions",
  formula('=IF(AND({a}{r}>={n},{a}{r}<={m}),"ضمن","خارج")', "ضمن المدى", "In range", params=[NUM(), number("n", "من؟", "From?"), number("m", "إلى؟", "To?")]), ctx="number")
A("insert_function", "إدراج دالة", "Insert a function", "أدرج دالة|قائمة الدوال|وش اسم المعادلة", "insert function|function list|formula helper", dialog("insertFunction"))
A("explain_formula_guide", "اشرح المعادلة", "Explain the formula", "اشرح المعادلة|اشرح لي هالمعادلة|وش تسوي هالمعادلة|اشرح الصيغة|تتبع الصيغة", "explain formula|what does this formula do",
  guide("حدد خلية الصيغة|من تبويب «صيغ» اضغط «إظهار الصيغ» لترى كل الصيغ|«تتبع السوابق» يرسم الخلايا الداخلة فيها|«تقييم الصيغة» يحسبها خطوة خطوة", "Select the formula cell|Formulas tab: Show Formulas displays them all|Trace Precedents draws the input cells|Evaluate Formula walks through it"), kw="صيغة|formula")
A("lock_reference_guide", "تثبيت المرجع بعلامة $", "Lock a reference with $", "علامة الدولار|تثبيت الخلية في المعادلة|المرجع يتحرك", "dollar sign reference|absolute reference|f4",
  guide("أثناء كتابة الصيغة ضع المؤشر على المرجع|اضغط F4 ليصير $A$1|$A1 يثبت العمود فقط و A$1 يثبت الصف فقط", "While editing, put the cursor on the reference|Press F4 to make it $A$1|$A1 locks the column only, A$1 the row only"))

# ---- dates and time ----
def d(ident, ar, en, say, say_en, f, h_ar, h_en, params=None, fmt=None):
    A(ident, ar, en, say, say_en, formula(f, h_ar, h_en, params=params or [DAT()], fmt=fmt), ctx="date")


d("age_from_date", "العمر من تاريخ الميلاد", "Age from birth date", "احسب العمر|كم عمره|من تاريخ الميلاد", "calculate age|age from birth date", '=IFERROR(DATEDIF({a}{r},TODAY(),"y"),"")', "العمر", "Age")
d("service_years", "مدة الخدمة", "Length of service", "سنوات الخدمة|مدة العمل من تاريخ التعيين|كم له في الشركة", "years of service|tenure since hire",
  '=IFERROR(DATEDIF({a}{r},TODAY(),"y")&" سنة و"&DATEDIF({a}{r},TODAY(),"ym")&" شهر","")', "مدة الخدمة", "Service")
d("days_between", "الأيام بين تاريخين", "Days between two dates", "كم يوم بين تاريخين|المدة بالأيام", "days between dates|duration in days", "={b}{r}-{a}{r}", "الأيام", "Days",
  [DAT("a", "تاريخ البداية؟", "Start date?"), DAT("b", "تاريخ النهاية؟", "End date?")], fmt="0")
d("months_between", "الأشهر بين تاريخين", "Months between", "كم شهر بين|المدة بالشهور", "months between", '=IFERROR(DATEDIF({a}{r},{b}{r},"m"),"")', "الأشهر", "Months",
  [DAT("a", "تاريخ البداية؟", "Start date?"), DAT("b", "تاريخ النهاية؟", "End date?")])
d("working_days", "أيام العمل بين تاريخين", "Working days (Sun-Thu)", "أيام العمل|أيام الدوام بين تاريخين|بدون الجمعة والسبت", "working days|networkdays|business days|working days between two dates",
  "=NETWORKDAYS.INTL({a}{r},{b}{r},7)", "أيام العمل", "Work days", [DAT("a", "تاريخ البداية؟", "Start date?"), DAT("b", "تاريخ النهاية؟", "End date?")], fmt="0")
d("due_date", "تاريخ بعد عدد أيام", "Date plus days", "تاريخ الاستحقاق|بعد 30 يوم|أضف أيام للتاريخ", "due date|add days to date", "={a}{r}+{n}", "الاستحقاق", "Due",
  [DAT(), number("n", "بعد كم يوم؟", "How many days?", (15, 30, 60))], fmt="dd/mm/yyyy")
d("workday_after", "تاريخ بعد أيام عمل", "Date after working days", "بعد كم يوم عمل|موعد التسليم بأيام العمل", "workday|after working days", "=WORKDAY.INTL({a}{r},{n},7)", "التسليم", "Delivery",
  [DAT(), number("n", "كم يوم عمل؟", "Working days?", (5, 10, 20))], fmt="dd/mm/yyyy")
d("add_months", "تاريخ بعد أشهر", "Date plus months", "بعد ثلاثة أشهر|نهاية التجربة|أضف شهور", "add months|edate|probation end", "=EDATE({a}{r},{n})", "بعد الأشهر", "Later",
  [DAT(), number("n", "كم شهر؟", "How many months?", (3, 6, 12))], fmt="dd/mm/yyyy")
d("end_of_month", "آخر يوم في الشهر", "End of month", "آخر الشهر|نهاية الشهر", "end of month|eomonth", "=EOMONTH({a}{r},0)", "آخر الشهر", "Month end", fmt="dd/mm/yyyy")
d("days_until", "كم باقي من الأيام", "Days remaining", "كم باقي على الانتهاء|العد التنازلي|متى تنتهي", "days remaining|days until expiry", "={a}{r}-TODAY()", "الباقي", "Days left", fmt="0")
d("days_overdue", "أيام التأخير", "Days overdue", "كم يوم متأخر|أيام التأخير|متأخرات|متأخرة كم يوم|الفواتير المتأخرة كم يوم", "days overdue|how late", "=MAX(TODAY()-{a}{r},0)", "أيام التأخير", "Overdue", fmt="0")
d("expiry_status", "حالة الانتهاء", "Expiry status", "منتهي أو ساري|قرب ينتهي|حالة العقد", "expired or valid|expiry status",
  '=IF({a}{r}<TODAY(),"منتهي",IF({a}{r}-TODAY()<=60,"قرب ينتهي","ساري"))', "الحالة", "Status")
d("aging_buckets", "أعمار الديون", "Aging buckets", "أعمار الديون|تصنيف المتأخرات 30 60 90", "aging report|30 60 90 days",
  '=IFS(TODAY()-{a}{r}<=30,"0-30",TODAY()-{a}{r}<=60,"31-60",TODAY()-{a}{r}<=90,"61-90",TRUE,"+90")', "الفئة", "Bucket")
d("month_name", "اسم الشهر من التاريخ", "Month name", "طلع اسم الشهر|عمود الشهر", "month name|extract month", '=TEXT({a}{r},"mmmm")', "الشهر", "Month")
d("month_number", "رقم الشهر", "Month number", "رقم الشهر من التاريخ", "month number", "=MONTH({a}{r})", "رقم الشهر", "Month no.")
d("year_from_date", "السنة من التاريخ", "Year", "طلع السنة|عمود السنة", "extract year", "=YEAR({a}{r})", "السنة", "Year")
d("day_name", "اسم اليوم", "Weekday name", "اسم اليوم|أي يوم يوافق", "day name|weekday", '=TEXT({a}{r},"dddd")', "اليوم", "Day")
d("week_number", "رقم الأسبوع", "Week number", "رقم الأسبوع", "week number", "=ISOWEEKNUM({a}{r})", "الأسبوع", "Week")
d("quarter_from_date", "الربع السنوي", "Quarter", "أي ربع|الربع السنوي", "quarter of date", '="Q"&ROUNDUP(MONTH({a}{r})/3,0)', "الربع", "Quarter")
d("is_weekend", "هل هو يوم إجازة", "Is it a weekend", "هل التاريخ إجازة|جمعة أو سبت", "is weekend", '=IF(WEEKDAY({a}{r})>5,"إجازة","دوام")', "نوع اليوم", "Day type")
d("next_birthday", "عيد الميلاد القادم", "Next birthday", "متى عيد ميلاده|الذكرى السنوية القادمة", "next birthday|anniversary", "=EDATE({a}{r},12*(DATEDIF({a}{r},TODAY(),\"y\")+1))", "القادم", "Next", fmt="dd/mm/yyyy")
d("hijri_date", "التاريخ الهجري", "Hijri date", "حول للهجري|التاريخ بالهجري|ميلادي إلى هجري", "hijri date|convert to hijri|islamic calendar", '=TEXT({a}{r},"[$-1170000]b2dd/mm/yyyy")', "هجري", "Hijri")
d("date_to_text", "التاريخ كنص عربي", "Date as Arabic text", "اكتب التاريخ بالكلمات|تاريخ مقروء", "date as text", '=TEXT({a}{r},"[$-ar-SA]d mmmm yyyy")', "التاريخ نصًا", "Date text")
A("today_date", "تاريخ اليوم", "Today's date", "تاريخ اليوم|حط التاريخ|إدراج تاريخ اليوم", "today date|insert today",
  options(("يتحدث كل يوم", "Updates daily", [step("cell.set", cell="{cell}", input="=TODAY()")]),
          ("ثابت", "Fixed", [step("cell.set", cell="{cell}", input="{today}")])))
A("now_time", "الوقت والتاريخ الآن", "Current date and time", "الوقت الحالي|حط الساعة|التاريخ والوقت", "current time|now", cmd("cell.set", {"cell": "{cell}", "input": "=NOW()"}))
A("hours_worked", "ساعات العمل من الدخول والخروج", "Hours worked", "احسب ساعات الدوام|الحضور والانصراف|كم ساعة اشتغل", "hours worked|time difference|attendance",
  formula("=ROUND(MOD({b}{r}-{a}{r},1)*24,2)", "الساعات", "Hours", params=[column("a", "عمود وقت الدخول؟", "Clock-in column?"), column("b", "عمود وقت الخروج؟", "Clock-out column?")], fmt="0.00"))
A("late_minutes", "دقائق التأخير", "Minutes late", "كم دقيقة تأخر|التأخير عن الدوام", "minutes late|late arrival",
  formula("=MAX(ROUND((MOD({a}{r},1)-TIME({n},0,0))*1440,0),0)", "دقائق التأخير", "Late", params=[column("a", "عمود وقت الحضور؟", "Arrival column?"), number("n", "الدوام يبدأ الساعة؟", "Work starts at hour?", (7, 8, 9))], fmt="0"))
