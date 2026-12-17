"""Rows, columns, sheets, view, charts, validation, protection, printing, files, objects."""
from catalogue_base import *

SEL = "{sel}"


def one(ident, ar, en, say, say_en, command, args=None, **kw):
    A(ident, ar, en, say, say_en, cmd(command, args or {}), **kw)


# ---- rows and columns ----
one("insert_row", "إدراج صف", "Insert rows", "أضف صف|دخل سطر جديد|إدراج صف فوق", "insert row|add a row", "home.insertRows", {"rows": "{sel_rows}"})
one("insert_column", "إدراج عمود", "Insert columns", "أضف عمود|دخل عمود جديد", "insert column|add a column", "home.insertColumns", {"cols": "{sel_cols}"})
one("delete_row", "حذف الصف", "Delete rows", "احذف الصف|شيل السطر", "delete row|remove row", "home.deleteRows", {"rows": "{sel_rows}"})
one("delete_column", "حذف العمود", "Delete columns", "احذف العمود|شيل العمود", "delete column|remove column", "home.deleteColumns", {"cols": "{sel_cols}"})
one("insert_cells", "إدراج خلايا", "Insert cells", "أدرج خلايا وادفع لتحت", "insert cells", "home.insertCells", {"range": SEL, "shift": "down"})
one("delete_cells", "حذف خلايا", "Delete cells", "احذف خلايا واسحب لفوق", "delete cells", "home.deleteCells", {"range": SEL, "shift": "up"})
one("hide_rows", "إخفاء الصفوف", "Hide rows", "خبي الصف|اخف السطور", "hide rows", "home.hideRows", {"rows": "{sel_rows}"})
one("hide_columns", "إخفاء الأعمدة", "Hide columns", "خبي العمود|اخف الأعمدة", "hide columns", "home.hideColumns", {"cols": "{sel_cols}"})
one("unhide_rows", "إظهار الصفوف المخفية", "Unhide rows", "اظهر الصفوف المخفية|صفوف مختفية", "unhide rows|show hidden rows", "home.unhideRows", {"rows": "1:1048576"})
one("unhide_columns", "إظهار الأعمدة المخفية", "Unhide columns", "اظهر الأعمدة المخفية|ما ألاقي العمود|أعمدة مختفية", "unhide columns|show hidden columns|hidden columns", "home.unhideColumns", {"cols": "A:XFD"})
one("move_column_first", "نقل الأعمدة المحددة للبداية", "Move columns to the start", "انقل العمود للأول|قدم العمود", "move column to start", "sheet.moveColumns", {"cols": "{sel_cols}", "before": 0})
one("group_rows", "تجميع الصفوف (طي)", "Group rows", "جمع الصفوف|طي السطور|مخطط تفصيلي", "group rows|outline", "data.group", {"rows": "{sel_rows}"})
one("group_columns", "تجميع الأعمدة (طي)", "Group columns", "جمع الأعمدة|طي الأعمدة", "group columns", "data.group", {"cols": "{sel_cols}"})
one("ungroup_rows", "فك تجميع الصفوف", "Ungroup rows", "فك التجميع|الغ الطي", "ungroup", "data.ungroup", {"rows": "{sel_rows}"})
one("collapse_outline", "طي كل التفاصيل", "Collapse to summaries", "اطو التفاصيل|اعرض المجاميع فقط", "collapse outline|show summary only", "data.showLevels", {"rows": 1})
one("expand_outline", "فتح كل التفاصيل", "Expand all details", "افتح كل التفاصيل", "expand outline", "data.showLevels", {"rows": 8})

# ---- freeze and view ----
A("freeze_header", "تثبيت العناوين", "Freeze headers", "ثبت العنوان|جمد الصف الأول|ثبت الصف الأول|العنوان يختفي لما انزل|ثبت العمود", "freeze top row|freeze panes|keep headers visible", builtin("freeze"))
one("freeze_first_column", "تثبيت العمود الأول", "Freeze first column", "ثبت العمود الأول", "freeze first column", "view.freezeFirstColumn")
one("freeze_here", "تثبيت عند الخلية المحددة", "Freeze at the selected cell", "ثبت من هنا|جمد عند الخلية", "freeze at selection", "view.freezePanes", {"cell": "{cell}"})
one("unfreeze", "فك التجميد", "Unfreeze panes", "فك التجميد|الغ التثبيت", "unfreeze panes", "view.unfreezePanes")
one("sheet_rtl", "الورقة من اليمين لليسار", "Sheet right to left", "خل الورقة من اليمين|اتجاه عربي للورقة", "right to left sheet", "view.rightToLeft", {"on": True})
one("sheet_ltr", "الورقة من اليسار لليمين", "Sheet left to right", "خل الورقة من اليسار|اتجاه إنجليزي", "left to right sheet", "view.rightToLeft", {"on": False})
one("gridlines_off", "إخفاء خطوط الشبكة", "Hide gridlines", "اخف خطوط الشبكة|بدون خطوط خلف البيانات", "hide gridlines", "view.gridlines", {"on": False})
one("gridlines_on", "إظهار خطوط الشبكة", "Show gridlines", "اظهر خطوط الشبكة|الخطوط اختفت", "show gridlines", "view.gridlines", {"on": True})
one("headings_off", "إخفاء رؤوس الصفوف والأعمدة", "Hide headings", "اخف حروف الأعمدة وأرقام الصفوف", "hide headings", "view.headings", {"on": False})
one("zeros_off", "إخفاء الأصفار", "Hide zero values", "اخف الأصفار|لا تطلع الصفر", "hide zeros", "view.showZeros", {"on": False})
one("zeros_on", "إظهار الأصفار", "Show zero values", "اظهر الأصفار", "show zeros", "view.showZeros", {"on": True})
one("show_formulas", "إظهار الصيغ", "Show formulas", "وريني المعادلات|اظهر الصيغ في الخلايا", "show formulas", "formulas.showFormulas", {"on": True})
one("hide_formulas_view", "إظهار النتائج بدل الصيغ", "Show results again", "رجع النتائج بدل المعادلات|المعادلة طالعة نص", "show results not formulas", "formulas.showFormulas", {"on": False})
one("manual_calc", "الحساب اليدوي", "Manual calculation", "وقف الحساب التلقائي|الملف ثقيل من الحساب", "manual calculation", "formulas.calculationOptions", {"mode": "manual"})
one("auto_calc", "الحساب التلقائي", "Automatic calculation", "المعادلات ما تتحدث|رجع الحساب التلقائي", "automatic calculation|formulas not updating", "formulas.calculationOptions", {"mode": "automatic"})

# ---- sheets ----
one("sheet_new", "ورقة جديدة", "New sheet", "ورقة جديدة|أضف شيت", "new sheet|add worksheet", "home.insertSheet")
one("sheet_delete", "حذف الورقة", "Delete sheet", "احذف الورقة|شيل الشيت", "delete sheet", "home.deleteSheet")
A("sheet_rename", "إعادة تسمية الورقة", "Rename sheet", "غير اسم الورقة|سم الشيت", "rename sheet", cmd("sheet.rename", {"name": "{text}"}, params=[text("text", "الاسم الجديد؟", "New name?")]))
one("sheet_duplicate", "نسخة من الورقة", "Duplicate sheet", "انسخ الورقة|نسخة من الشيت", "duplicate sheet|copy sheet", "sheet.move", {"copy": True, "to": 999})
one("sheet_hide", "إخفاء الورقة", "Hide sheet", "اخف الورقة|خبي الشيت", "hide sheet", "sheet.hide")
A("sheet_unhide", "إظهار ورقة مخفية", "Unhide sheet", "اظهر الورقة المخفية|ورقة مختفية", "unhide sheet", cmd("sheet.unhide", {"sheet": "{text}"}, params=[text("text", "اسم الورقة المخفية؟", "Hidden sheet name?")]))
A("sheet_color", "لون تبويب الورقة", "Sheet tab colour", "لون الورقة من تحت|لون التبويب", "tab color", cmd("sheet.tabColor", {"color": "{color}"}, params=[color()]))
one("workbook_protect", "حماية هيكل المصنف", "Protect workbook structure", "امنع حذف الأوراق|احم المصنف", "protect workbook", "review.protectWorkbook", {"on": True})

# ---- charts ----
A("chart_create", "رسم مخطط", "Insert chart", "مخطط|رسم بياني|سو رسم بياني|شارت|ارسم الأرقام|وريني الاتجاه", "make a chart|graph|plot|chart", builtin("chart"), kw="بياني")


def chart(ident, ar, en, say, say_en, kind, sub=None):
    p = {"range": "{range}", "type": kind}
    if sub:
        p["subtype"] = sub
    A(ident, ar, en, say, say_en, cmd("insert.chart", p), kw="مخطط|chart")


chart("chart_column", "مخطط أعمدة", "Column chart", "مخطط أعمدة|رسم عمودي|أعمدة بيانية", "column chart", "column")
chart("chart_column_stacked", "أعمدة مكدّسة", "Stacked columns", "أعمدة مكدسة|أعمدة فوق بعض", "stacked column chart", "column", "stacked")
chart("chart_column_100", "أعمدة مكدّسة 100%", "100% stacked columns", "أعمدة نسب مئوية", "100 percent stacked", "column", "stacked100")
chart("chart_bar", "مخطط أشرطة أفقية", "Bar chart", "مخطط أشرطة|رسم أفقي|أعمدة بالعرض", "bar chart|horizontal bars", "bar")
chart("chart_bar_stacked", "أشرطة مكدّسة", "Stacked bars", "أشرطة مكدسة", "stacked bar chart", "bar", "stacked")
chart("chart_line", "مخطط خطي", "Line chart", "مخطط خطي|رسم خط|منحنى|التغير مع الوقت", "line chart|trend over time", "line")
chart("chart_line_markers", "خط بنقاط", "Line with markers", "خط فيه نقاط", "line with markers", "line", "markers")
chart("chart_pie", "مخطط دائري", "Pie chart", "مخطط دائري|رسم دائري|فطيرة|النسب كدائرة", "pie chart", "pie")
chart("chart_doughnut", "مخطط حلقي", "Doughnut chart", "مخطط حلقة|دونات", "doughnut chart", "doughnut")
chart("chart_area", "مخطط مساحي", "Area chart", "مخطط مساحي", "area chart", "area")
chart("chart_scatter", "مخطط نقاط مبعثرة", "Scatter chart", "مخطط مبعثر|نقاط|العلاقة بين متغيرين", "scatter plot|xy chart", "scatter")
chart("chart_radar", "مخطط راداري", "Radar chart", "مخطط رادار|شبكة العنكبوت", "radar chart|spider chart", "radar")
chart("chart_combo", "مخطط مركّب أعمدة وخط", "Combo chart", "أعمدة وخط مع بعض|مخطط مركب", "combo chart", "combo")
chart("chart_histogram", "مدرج تكراري", "Histogram", "هيستوجرام|مدرج تكراري", "histogram", "histogram")
chart("chart_pareto", "مخطط باريتو", "Pareto chart", "باريتو|80 20", "pareto chart", "pareto")
chart("chart_waterfall", "مخطط شلال", "Waterfall chart", "مخطط الشلال|جسر الأرباح", "waterfall chart", "waterfall")
chart("chart_funnel", "مخطط قمع", "Funnel chart", "مخطط القمع|مراحل المبيعات", "funnel chart", "funnel")
chart("chart_treemap", "خريطة شجرية", "Treemap", "خريطة شجرية|مربعات بالحجم", "treemap", "treemap")
chart("chart_sunburst", "مخطط شمسي", "Sunburst", "مخطط شمسي|حلقات متداخلة", "sunburst chart", "sunburst")
chart("chart_box", "مخطط الصندوق", "Box and whisker", "مخطط الصندوق|التوزيع والقيم الشاذة", "box plot", "boxWhisker")
chart("chart_bubble", "مخطط فقاعات", "Bubble chart", "فقاعات", "bubble chart", "bubble")


def chart_edit(ident, ar, en, say, say_en, command, args, **extra):
    A(ident, ar, en, say, say_en, cmd(command, args, **extra), kw="مخطط|رسم|chart")


chart_edit("chart_title", "عنوان المخطط", "Chart title", "حط عنوان للرسم|سم المخطط", "chart title", "chart.set", {"title": "{text}"}, params=[text("text", "عنوان المخطط؟", "Chart title?")])
chart_edit("chart_labels", "أرقام على المخطط", "Data labels", "اظهر الأرقام على الرسم|تسميات البيانات", "data labels", "chart.addElement", {"element": "dataLabels", "on": True})
chart_edit("chart_legend", "مفتاح المخطط", "Chart legend", "مفتاح الرسم|وسيلة الإيضاح", "chart legend", "chart.set", {"legend": "bottom"})
chart_edit("chart_no_legend", "إخفاء مفتاح المخطط", "Hide legend", "شيل مفتاح الرسم", "remove legend", "chart.set", {"legend": "none"})
chart_edit("chart_trendline", "خط الاتجاه", "Trendline", "خط اتجاه|التوقع على الرسم", "trendline", "chart.addElement", {"element": "trendline", "on": True})
chart_edit("chart_axis_titles", "عناوين المحاور", "Axis titles", "عناوين المحاور|سم المحور", "axis titles", "chart.addElement", {"element": "axisTitles", "on": True})
chart_edit("chart_data_table", "جدول البيانات تحت المخطط", "Data table under chart", "اظهر الأرقام تحت الرسم", "chart data table", "chart.addElement", {"element": "dataTable", "on": True})
chart_edit("chart_gridlines_off", "إخفاء خطوط المخطط", "Hide chart gridlines", "شيل الخطوط من الرسم", "remove chart gridlines", "chart.addElement", {"element": "gridlines", "on": False})
chart_edit("chart_switch", "تبديل صفوف وأعمدة المخطط", "Switch chart rows and columns", "اقلب محاور الرسم|المحاور معكوسة", "switch row column", "chart.switchRowColumn", {})
chart_edit("chart_to_sheet", "نقل المخطط لورقة", "Move chart to a sheet", "انقل الرسم لورقة ثانية", "move chart to sheet", "chart.move", {"sheet": "{text}"}, params=[text("text", "اسم الورقة؟", "Sheet name?")])
chart_edit("chart_delete", "حذف المخطط", "Delete chart", "احذف الرسم البياني|شيل المخطط", "delete chart", "chart.delete", {})
A("chart_colors", "ألوان المخطط", "Chart colours", "غير ألوان الرسم|ألوان المخطط", "chart colors",
  options(("ملوّن", "Colourful", [step("chart.changeColors", palette="colorful")]), ("لون واحد", "One colour", [step("chart.changeColors", palette="monochrome")])), kw="مخطط|chart")
A("chart_next_style", "نمط آخر للمخطط", "Another chart style", "نمط ثاني للمخطط|ستايل ثاني للشارت", "another chart style", builtin("chartstyle"), kw="مخطط|chart")
A("chart_next_color", "ألوان أخرى للمخطط", "Other chart colours", "ألوان ثانية للمخطط|لون ثاني للشارت", "other chart colors", builtin("chartcolor"), kw="مخطط|chart")
A("chart_change_type", "غيّر نوع المخطط", "Change chart type", "غير نوع الرسم|خليه أعمدة أو خطي", "change chart type",
  options(("خطي", "Line", [step("chart.set", type="line")]), ("أشرطة أفقية", "Bar", [step("chart.set", type="bar")]), ("دائري", "Pie", [step("chart.set", type="pie")]), ("أعمدة", "Column", [step("chart.set", type="column")])), kw="مخطط|رسم|chart")
A("chart_new_sheet", "انقل المخطط لورقة جديدة", "Move chart to a new sheet", "انقل الرسم لورقة جديدة|حط المخطط في ورقة لحاله", "move chart to a new sheet", builtin("chartsheet"), kw="مخطط|رسم|chart")
A("pivot_add_field", "أضف حقلًا للمحوري", "Add a pivot field", "أضف حقل للجدول المحوري|زيد عمود في المحوري", "add pivot field", builtin("pivotfield"), kw="محوري|pivot")
A("pivot_average", "المحوري بالمتوسط", "Pivot shows averages", "غير الحساب إلى متوسط|المحوري بالمتوسط", "pivot average", cmd("pivot.valueSettings", {"index": 0, "func": "average"}), kw="محوري|pivot")
A("chart_recommend", "اقتراح مخطط مناسب", "Suggest a chart", "وش أنسب رسم|اقترح علي مخطط", "recommend a chart|which chart", builtin("chart"))
A("sparklines", "مخططات مصغّرة في الخلايا", "Sparklines", "رسم صغير داخل الخلية|سباركلاين|خط الاتجاه لكل صف", "sparklines|mini chart in cell", cmd("analysis.addSparklines", {"range": "{sel}"}))
A("sparklines_columns", "أعمدة مصغّرة في الخلايا", "Column sparklines", "أعمدة صغيرة في الخلية", "column sparklines", cmd("analysis.addSparklines", {"range": "{sel}", "type": "column"}))

# ---- quick analysis ----
A("quick_percent_total", "نسبة كل عمود من الإجمالي", "Percent of total row", "نسبة من الإجمالي تحت الجدول", "percent total row", cmd("analysis.addTotal", {"function": "percentTotal", "range": "{sel}"}), ctx="number")
A("quick_running_total_row", "مجموع تراكمي تحت المحدد", "Running total row", "تراكمي تحت المحدد", "running total row", cmd("analysis.addTotal", {"function": "runningTotal", "range": "{sel}"}), ctx="number")

# ---- validation and input ----
A("dropdown_list", "قائمة منسدلة", "Drop-down list", "قائمة منسدلة|خلية فيها خيارات|اختار من قائمة|قائمة نعم ولا", "drop down list|data validation list|choose from options|add a dropdown list|dropdown",
  options(("من اللي تكتبه", "From your list", [step("data.validation", range=SEL, type="list", formula1="\"{text}\"")]),
          ("نعم / لا", "Yes / no", [step("data.validation", range=SEL, type="list", formula1="\"نعم,لا\"")]),
          ("مدفوع / معلّق / ملغي", "Paid / pending / cancelled", [step("data.validation", range=SEL, type="list", formula1="\"مدفوع,معلق,ملغي\"")]),
          params=[text("text", "الخيارات مفصولة بفاصلة؟", "Options, comma separated?", ("نعم,لا", "مكتمل,قيد العمل"))]))
A("validate_number", "أرقام فقط في الخلايا", "Allow numbers only", "امنع كتابة غير الأرقام|أرقام فقط", "numbers only|validation whole number",
  cmd("data.validation", {"range": SEL, "type": "decimal", "operator": "between", "formula1": "{n}", "formula2": "{m}"}, params=[number("n", "أقل قيمة مسموحة؟", "Minimum?", (0, 1)), number("m", "أكبر قيمة؟", "Maximum?", (100, 1000000))]))
A("validate_date", "تواريخ فقط في الخلايا", "Allow dates only", "لا يقبل إلا تاريخ", "dates only validation",
  cmd("data.validation", {"range": SEL, "type": "date", "operator": "greaterOrEqual", "formula1": "1/1/1990"}), ctx="date")
A("validate_length", "طول محدد للنص", "Limit text length", "لا يزيد عن عشر حروف|رقم الهوية 10 خانات فقط", "limit text length",
  cmd("data.validation", {"range": SEL, "type": "textLength", "operator": "equal", "formula1": "{n}"}, params=[number("n", "كم خانة بالضبط؟", "Exactly how many characters?", (10, 24))]))
A("validate_no_duplicates", "منع إدخال المكرر", "Block duplicate entries", "لا يسمح بالتكرار عند الكتابة", "prevent duplicates",
  cmd("data.validation", {"range": "{body:a}", "type": "custom", "formula1": "=COUNTIF({body$:a},{a}{row1})=1"}, params=[column("a")]))
one("validation_remove", "إزالة التحقق من الإدخال", "Remove validation", "شيل القائمة المنسدلة|امسح قيود الإدخال", "remove validation|remove dropdown", "data.validation", {"range": SEL, "type": "any"})
A("validation_dialog", "نافذة التحقق من الإدخال", "Data validation dialog", "التحقق من صحة البيانات|قيود الإدخال", "data validation settings", dialog("dataValidation"))
one("checkbox_insert", "مربعات اختيار", "Checkboxes", "مربع اختيار|تشيك بوكس|علامة صح", "checkbox|tick boxes", "insert.checkbox", {"range": SEL})
one("insert_slider", "شريط تمرير رقمي", "Slider control", "سلايدر|شريط تحكم بالرقم", "slider", "insert.slider", {"at": "{cell}"})
one("insert_spin", "زر زيادة ونقص", "Spin button", "زر زيادة ونقص", "spin button", "insert.spinButton", {"at": "{cell}"})

# ---- protection ----
A("protect_sheet", "حماية الورقة", "Protect sheet", "قفل الورقة|امنع التعديل|احم الورقة|حط كلمة سر للورقة", "protect sheet|lock the sheet",
  options(("بدون كلمة سر", "No password", [step("review.protectSheet")]), ("بدون كلمة سر، مع السماح بالترتيب والفلتر", "Allow sort and filter", [step("review.protectSheet", sort=True, autofilter=True)])))
A("protect_password", "حماية بكلمة سر", "Protect with a password", "حماية بكلمة مرور", "password protect sheet", dialog("protectSheet"))
one("unprotect_sheet", "فك حماية الورقة", "Unprotect sheet", "فك القفل|الغ حماية الورقة", "unprotect sheet|unlock", "review.unprotectSheet")
one("unlock_input_cells", "السماح بتعديل خلايا محددة", "Unlock input cells", "خلي هالخلايا تتعدل|فك قفل خلايا الإدخال", "unlock cells for input", "home.lockCell", {"range": SEL, "on": False})
one("lock_cells", "قفل خلايا محددة", "Lock cells", "قفل الخلايا المحددة", "lock cells", "home.lockCell", {"range": SEL, "on": True})

# ---- comments and links ----
A("add_comment", "إضافة تعليق", "Add comment", "أضف تعليق|ملاحظة على الخلية", "add comment", cmd("review.newComment", {"cell": "{cell}", "text": "{text}"}, params=[text("text", "نص التعليق؟", "Comment text?")]))
A("add_note", "إضافة ملاحظة", "Add note", "ضف نوت|ملاحظة صفراء", "add note", cmd("review.newNote", {"cell": "{cell}", "text": "{text}"}, params=[text("text", "نص الملاحظة؟", "Note text?")]))
one("delete_comment", "حذف التعليق", "Delete comment", "احذف التعليق", "delete comment", "review.deleteComment", {"cell": "{cell}"})
one("clear_comments", "مسح كل التعليقات في المحدد", "Clear comments", "شيل كل التعليقات", "clear all comments", "edit.clearComments", {"range": SEL})
one("convert_notes", "تحويل الملاحظات لتعليقات", "Notes to comments", "حول النوت لتعليقات", "convert notes to comments", "review.convertToComments")
A("show_comments", "لوحة التعليقات", "Comments pane", "اعرض التعليقات", "show comments", dialog("comments"))
A("insert_link", "إدراج رابط", "Insert link", "أضف رابط|حط لينك|رابط تشعبي", "insert link|hyperlink", dialog("insertLink"))
one("remove_links", "إزالة الروابط", "Remove links", "شيل الروابط|الغ اللينك", "remove hyperlinks", "edit.clearHyperlinks", {"range": SEL})

# ---- clipboard and editing ----
one("paste_values", "لصق القيم فقط", "Paste values", "الصق قيم فقط|بدون المعادلات", "paste values", "edit.pasteSpecial", {"what": "values"})
one("paste_transpose", "لصق مع تبديل", "Paste transposed", "الصق بالمقلوب|لصق خاص تبديل", "paste transpose", "edit.pasteSpecial", {"what": "all", "transpose": True})
one("paste_widths", "لصق عرض الأعمدة", "Paste column widths", "الصق نفس عرض الأعمدة", "paste column widths", "edit.pasteSpecial", {"what": "columnWidths"})
A("paste_special", "لصق خاص", "Paste special", "لصق خاص|خيارات اللصق", "paste special", dialog("pasteSpecial"))
A("formulas_to_values", "تحويل الصيغ إلى قيم", "Formulas to values", "حول المعادلات لقيم|ثبت النتائج|شيل المعادلات وخل الأرقام", "formulas to values|freeze results", builtin("toValues"))
one("clear_contents", "مسح المحتوى", "Clear contents", "امسح المحتوى|فضي الخلايا", "clear contents|empty cells", "edit.clearContents", {"range": SEL})
one("clear_all", "مسح الكل", "Clear everything", "امسح كل شي من الخلايا", "clear all", "edit.clearAll", {"range": SEL})
one("undo_last", "تراجع", "Undo", "تراجع|ارجع خطوة|الغ آخر شي", "undo", "edit.undo")
one("redo_last", "إعادة", "Redo", "أعد الخطوة|رجعها", "redo", "edit.redo")
A("go_to_cell", "الانتقال إلى خلية", "Go to a cell", "روح للخلية|انتقل إلى", "go to cell|jump to", dialog("goTo"))
one("select_all", "تحديد الكل", "Select all", "حدد الكل", "select all", "edit.selectAll")

# ---- names ----
A("define_name", "تسمية نطاق", "Name a range", "سم النطاق|تعريف اسم", "define name|named range", cmd("formulas.defineName", {"name": "{text}"}, params=[text("text", "الاسم؟", "Name?")]))
A("name_manager", "مدير الأسماء", "Name manager", "الأسماء المعرفة|مدير الأسماء", "name manager", dialog("nameManager"))
one("names_from_headers", "أسماء من العناوين", "Names from headers", "سم الأعمدة من عناوينها", "create names from selection", "formulas.createFromSelection", {"range": "{range}"})

# ---- what-if ----
A("goal_seek", "البحث عن الهدف", "Goal seek", "كم لازم أبيع عشان|البحث عن الهدف|وش القيمة اللي تعطيني", "goal seek|what value gives", dialog("goalSeek"))
A("solver", "الحلّال", "Solver", "سولفر|أفضل توزيع|تعظيم الربح بقيود", "solver|optimize", dialog("solver"))
A("data_table", "جدول البيانات (ماذا لو)", "What-if data table", "جدول ماذا لو|تحليل الحساسية", "data table what if|sensitivity", cmd("data.dataTable"))
A("scenarios", "مدير السيناريوهات", "Scenarios", "سيناريوهات|متفائل ومتشائم", "scenario manager", cmd("data.scenarioManager"))
A("forecast", "توقع مستقبلي", "Forecast", "توقع المبيعات|تنبؤ الأشهر القادمة", "forecast|predict next months", cmd("data.forecastSheet", {"range": "{range}"}), ctx="date|number")
A("data_analysis", "تحليل البيانات الإحصائي", "Data analysis tools", "أدوات التحليل|انحدار|اختبار t", "data analysis toolpak|regression|anova", dialog("analysisToolPak"))

# ---- page and print ----
A("print_fit_page", "ملاءمة في صفحة واحدة", "Fit on one page", "خل الورقة في صفحة وحدة|صغرها لصفحة|الجدول ينقطع بالطباعة|الطباعة تقطع الأعمدة|الطباعة مقطوعة", "fit to one page|fit sheet on a page",
  options(("كل الورقة في صفحة", "Whole sheet, one page", [step("pageLayout.scaleToFit", width=1, height=1)]),
          ("عرض صفحة واحدة", "One page wide", [step("pageLayout.scaleToFit", width=1, height=0)]),
          ("الحجم الطبيعي", "Normal size", [step("pageLayout.scaleToFit", scale=100)])))
A("print_landscape", "طباعة بالعرض", "Landscape", "اطبع بالعرض|ورقة أفقية", "landscape", cmd("pageLayout.orientation", {"orientation": "landscape"}))
A("print_portrait", "طباعة بالطول", "Portrait", "اطبع بالطول|ورقة رأسية", "portrait", cmd("pageLayout.orientation", {"orientation": "portrait"}))
A("paper_a4", "ورق A4", "A4 paper", "مقاس a4|ورق ايه فور", "a4 paper", cmd("pageLayout.size", {"paper": "A4"}))
A("paper_a3", "ورق A3", "A3 paper", "مقاس a3|ورق كبير للطباعة", "a3 paper", cmd("pageLayout.size", {"paper": "A3"}))
A("margins_narrow", "هوامش ضيقة", "Narrow margins", "هوامش ضيقة|صغر الهوامش", "narrow margins", cmd("pageLayout.margins", {"preset": "narrow"}))
A("margins_wide", "هوامش واسعة", "Wide margins", "هوامش واسعة", "wide margins", cmd("pageLayout.margins", {"preset": "wide"}))
A("print_area_set", "تحديد منطقة الطباعة", "Set print area", "اطبع المحدد فقط|منطقة الطباعة", "set print area|print selection", cmd("pageLayout.printArea", {"range": SEL}))
A("print_area_clear", "إلغاء منطقة الطباعة", "Clear print area", "الغ منطقة الطباعة", "clear print area", cmd("pageLayout.printArea", {"clear": True}))
A("print_titles", "تكرار العناوين في كل صفحة", "Repeat header rows", "كرر العناوين في كل صفحة|صف العنوان بكل ورقة", "print titles|repeat header row", cmd("pageLayout.printTitles", {"rows": "{hrow}:{hrow}"}))
A("print_gridlines", "طباعة خطوط الشبكة", "Print gridlines", "اطبع الخطوط|الخطوط ما تطلع بالطباعة", "print gridlines", cmd("pageLayout.printGridlines", {"on": True}))
A("print_headings", "طباعة رؤوس الصفوف والأعمدة", "Print headings", "اطبع أرقام الصفوف وحروف الأعمدة", "print headings", cmd("pageLayout.printHeadings", {"on": True}))
A("page_numbers", "أرقام الصفحات", "Page numbers", "رقم الصفحة|ترقيم الصفحات بالطباعة", "page numbers", cmd("pageLayout.headerFooter", {"footer": "&Cصفحة &P من &N"}))
A("header_title", "ترويسة بعنوان", "Page header title", "ترويسة|عنوان أعلى كل صفحة", "page header", cmd("pageLayout.headerFooter", {"header": "&C{text}"}, params=[text("text", "عنوان الترويسة؟", "Header text?")]))
A("header_date", "تاريخ الطباعة في التذييل", "Print date in footer", "تاريخ الطباعة أسفل الصفحة", "print date footer", cmd("pageLayout.headerFooter", {"footer": "&R&D"}))
A("page_break_here", "فاصل صفحة هنا", "Page break here", "ابدأ صفحة جديدة من هنا|فاصل صفحات", "insert page break", cmd("pageLayout.breaks", {"insert": True, "cell": "{cell}"}))
A("page_breaks_reset", "إعادة ضبط فواصل الصفحات", "Reset page breaks", "شيل فواصل الصفحات", "reset page breaks", cmd("pageLayout.breaks", {"reset": True}))
A("page_setup", "إعداد الصفحة", "Page setup", "إعداد الصفحة|خيارات الطباعة", "page setup", dialog("pageSetup"))
A("print_now", "طباعة", "Print", "اطبع|طباعة الورقة", "print", cmd("file.print"))
A("print_ready", "تجهيز الورقة للطباعة", "Get ready to print", "جهز للطباعة|رتبها للطباعة|جاهزة للتسليم", "prepare for printing|print ready",
  steps(step("pageLayout.orientation", orientation="landscape"), step("pageLayout.scaleToFit", width=1, height=0), step("pageLayout.printTitles", rows="{hrow}:{hrow}"),
        step("pageLayout.headerFooter", footer="&Cصفحة &P من &N")))

# ---- files ----
A("export_pdf", "تصدير PDF", "Export to PDF", "صدر pdf|احفظه بي دي اف|حوله pdf|ملف للإرسال", "export pdf|save as pdf", builtin("pdf"))
A("shrink_file", "تصغير حجم الملف", "Reduce file size", "صغر الملف|الملف كبير|قلل حجم الملف", "reduce file size|compress file", builtin("shrink"))
A("save_file", "حفظ", "Save", "احفظ الملف|حفظ", "save", cmd("file.save"))
A("save_as", "حفظ باسم", "Save as", "احفظ باسم|نسخة باسم جديد|احفظه csv", "save as|save copy|export csv", cmd("file.saveAs"))
A("open_file", "فتح ملف", "Open a file", "افتح ملف", "open file", cmd("file.open"))
A("new_file", "مصنف جديد", "New workbook", "ملف جديد|مصنف جديد", "new workbook", cmd("file.new"))
A("file_properties", "خصائص الملف", "File properties", "خصائص الملف|اسم المؤلف", "file properties", cmd("ui.backstage", {"page": "info"}))

# ---- objects ----
A("insert_picture", "إدراج صورة", "Insert picture", "أضف صورة|حط الشعار", "insert picture|add logo", dialog("insertPicture"))
one("insert_textbox", "مربع نص", "Text box", "مربع نص|صندوق كتابة", "text box", "insert.textBox", {"at": "{cell}"})
one("insert_shape_rect", "إدراج مستطيل", "Rectangle shape", "ارسم مستطيل|أضف شكل", "insert shape|rectangle", "insert.shape", {"kind": "rectangle", "at": "{cell}"})
one("insert_arrow", "إدراج سهم", "Arrow shape", "حط سهم", "insert arrow", "insert.shape", {"kind": "arrow", "at": "{cell}"})
A("insert_wordart", "عنوان مزخرف", "Word art", "عنوان مزخرف|وورد ارت", "wordart", cmd("insert.wordArt", {"text": "{text}"}, params=[text("text", "النص؟", "Text?")]))
A("insert_equation", "إدراج معادلة رياضية", "Equation", "معادلة رياضية مكتوبة", "insert equation", cmd("insert.equation", {"latex": "x^2", "cell": "{cell}"}))
A("insert_symbol", "رمز خاص", "Symbol", "أدرج رمز|علامة خاصة|رمز الريال", "insert symbol", cmd("insert.symbol", {"char": "{text}"}, params=[text("text", "أي رمز؟", "Which symbol?", ("✓", "€", "₪", "±", "×", "°"))]))
A("macro_record", "تسجيل ماكرو", "Record a macro", "سجل ماكرو|أتمتة الخطوات المتكررة", "record macro|automate repeated steps", dialog("recordMacro"))
A("macro_list", "وحدات الماكرو", "Macros", "الماكرو المحفوظ|شغل ماكرو", "macros|run macro", dialog("macros"))
