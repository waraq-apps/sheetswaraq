"""Every tool of the ribbon and its menus, with the names people call it by.

Line: anchor | open | Arabic name | English name | synonyms (comma separated).
`anchor` is the English tooltip of the ribbon button (the parent's, for a menu item).
`open`: P drop its list, H highlight it, D:name open a dialog, C:command run it, B:page File tab."""

# (ribbon tab, group Arabic, group English, lines)
GROUPS = [
("Home", "الحافظة", "Clipboard", """
Paste|H|لصق|Paste|لصق,الصق,بيست,paste
Cut|H|قص|Cut|قص,كت,cut
Copy|H|نسخ|Copy|نسخ,كوبي,copy
Format Painter (double-click to keep it on)|H|نسخ التنسيق|Format Painter|نسخ التنسيق,فرشاه,فرشه التنسيق,فورمات بينتر,format painter,brush
Paste|D:pasteSpecial|لصق خاص|Paste Special|لصق خاص,بيست سبيشل,paste special
Paste|D:pasteSpecial|لصق القيم فقط|Paste Values|لصق القيم,لصق ارقام بدون معادلات,paste values
Paste|D:pasteSpecial|تبديل الصفوف والأعمدة|Transpose|تبديل الصفوف والاعمده,ترانسبوز,اقلب الجدول,transpose
"""),
("Home", "الخط", "Font", """
Font Size|P|حجم الخط|Font Size|حجم الخط,كبر الخط,فونت سايز,سايز,font size
Increase Font Size|H|تكبير الخط|Increase Font Size|تكبير الخط,خط اكبر,increase font size,bigger font
Decrease Font Size|H|تصغير الخط|Decrease Font Size|تصغير الخط,خط اصغر,decrease font size,smaller font
Bold|H|غامق|Bold|غامق,عريض,بولد,bold,خط سميك
Italic|H|مائل|Italic|مائل,ايتالك,italic
Underline|P|تسطير|Underline|تسطير,تحته خط,خط تحت,اندرلاين,underline
Strikethrough|H|يتوسطه خط|Strikethrough|يتوسطه خط,شطب,مشطوب,خط في النص,strikethrough,strike
Borders|P|الحدود|Borders|حدود,بوردر,البوردر,بوردرات,اطار,اطارات,برواز,خطوط الجدول,border,borders
Borders|P|بدون حدود|No Border|شيل الحدود,بدون حدود,no border
Borders|P|رسم الحدود|Draw Border|رسم الحدود,ارسم حدود,draw border
Borders|P|نمط خط الحدود|Line Style|نمط الخط للحدود,شكل الحدود,سمك الحدود,خط متقطع,حدود متقطعة,line style,border style
Borders|P|لون خط الحدود|Line Color|لون الحدود,لون البوردر,لون خط الحدود,line color,border color
Fill Color|P|لون التعبئة|Fill Color|لون التعبئه,لون الخليه,لون الخلفيه,تظليل,تعبئه,فل كلر,fill color,fill,highlight cell
Font Color|P|لون الخط|Font Color|لون الخط,لون الكتابه,فونت كلر,font color,text color
"""),
("Home", "المحاذاة", "Alignment", """
Orientation|P|اتجاه النص|Orientation|اتجاه النص,ميلان النص,تدوير النص,نص عمودي,orientation,rotate text
Wrap Text|H|التفاف النص|Wrap Text|التفاف النص,التفاف,راب,رابر,راب تكست,النص في سطرين,wrap,wrap text
Decrease Indent|H|تقليل المسافة البادئة|Decrease Indent|تقليل المسافه البادئه,انقاص المسافه,decrease indent
Increase Indent|H|زيادة المسافة البادئة|Increase Indent|زياده المسافه البادئه,مسافه بادئه,انديت,indent,increase indent
Merge & Center|P|دمج وتوسيط|Merge & Center|دمج,دمج وتوسيط,دمج الخلايا,مرج,ميرج,merge,merge and center,merge cells
Merge & Center|P|إلغاء دمج الخلايا|Unmerge Cells|الغاء الدمج,فك الدمج,انميرج,unmerge
"""),
("Home", "الرقم", "Number", """
Accounting Number Format|P|تنسيق محاسبي|Accounting Format|محاسبي,تنسيق محاسبي,عمله,رمز العمله,ريال,كرنسي,currency,accounting
Percent Style|H|نسبة مئوية|Percent Style|نسبه مئويه,بالمئه,برسنت,percent,percentage
Comma Style|H|فاصلة الآلاف|Comma Style|فاصله الالاف,فواصل الارقام,كوما,comma,thousands separator,فواصل الالاف
Increase Decimal|H|زيادة المنازل العشرية|Increase Decimal|زياده المنازل العشريه,زياده الخانات,خانات عشريه,increase decimal,decimals
Decrease Decimal|H|تقليل المنازل العشرية|Decrease Decimal|تقليل المنازل العشريه,تقليل الخانات,شيل الفاصله العشريه,decrease decimal
"""),
("Home", "الأنماط", "Styles", """
Conditional Formatting|P|التنسيق الشرطي|Conditional Formatting|تنسيق شرطي,كوندشنال,كونديشنال فورماتنق,تلوين شرطي,conditional formatting,conditional
Conditional Formatting|P|أشرطة البيانات|Data Bars|اشرطه البيانات,داتا بار,data bars
Conditional Formatting|P|مقياس الألوان|Color Scales|مقياس الالوان,تدرج الوان,color scale
Conditional Formatting|P|مجموعات الأيقونات|Icon Sets|مجموعات الايقونات,ايقونات الحاله,اسهم في الخلايا,icon sets
Format as Table|P|تنسيق كجدول|Format as Table|تنسيق كجدول,تيبل,فورمات تيبل,فلتر تيبل,تنسيق الجدول,شكل الجدول,format as table,table style,format table
Cell Styles|P|أنماط الخلايا|Cell Styles|انماط الخلايا,ستايل الخليه,ستايلات,cell styles,styles
"""),
("Home", "الخلايا", "Cells", """
Insert|P|إدراج خلايا وصفوف|Insert Cells|ادراج صف,ادراج عمود,اضافه صف,اضافه عمود,انسرت,insert row,insert column,insert cells
Delete|P|حذف خلايا وصفوف|Delete Cells|حذف صف,حذف عمود,حذف خلايا,ديليت,delete row,delete column,delete cells
Format|P|تنسيق الخلايا والأبعاد|Format|فورمات,format,قائمه تنسيق
Format|D:rowHeight|ارتفاع الصف|Row Height|ارتفاع الصف,row height
Format|D:columnWidth|عرض العمود|Column Width|عرض العمود,حجم العمود,column width
Format|P|احتواء تلقائي للأعمدة|AutoFit Column Width|احتواء تلقائي,اوتو فت,وسع الاعمده,autofit,auto fit
Format|P|إخفاء وإظهار الصفوف والأعمدة|Hide & Unhide|اخفاء,اظهار,اخفاء العمود,اخفاء الصف,هايد,انهايد,hide,unhide
Format|D:renameSheet|إعادة تسمية الورقة|Rename Sheet|اعاده تسميه الورقه,غير اسم الشيت,rename sheet
Format|D:moveSheet|نقل أو نسخ الورقة|Move or Copy Sheet|نقل الورقه,نسخ الشيت,move sheet,copy sheet
Format|D:protectSheet|قفل الخلايا|Lock Cells|حمايه الشيت,قفل الخلايا,lock cell,lock cells
Format|D:formatCells|تنسيق الخلايا|Format Cells|تنسيق الخلايا,فورمات سيلز,خصائص الخليه,format cells
"""),
("Home", "التحرير", "Editing", """
AutoSum|P|جمع تلقائي|AutoSum|جمع تلقائي,اوتو سم,سيجما,علامه المجموع,autosum,auto sum,sigma
Fill|P|تعبئة|Fill|تعبئه لاسفل,تعبئه سلسله,فل داون,fill down,fill series,series
Clear|P|مسح|Clear|مسح,كلير,مسح التنسيق,مسح المحتوى,clear,clear formats
Sort & Filter|P|الفرز والتصفية|Sort & Filter|فرز وتصفيه,فلتر وترتيب,سورت اند فلتر,sort and filter
Find & Select|P|البحث والتحديد|Find & Select|بحث وتحديد,find and select
Find & Select|D:find|بحث|Find|بحث,ابحث,فايند,find,search
Find & Select|D:find|بحث واستبدال|Replace|استبدال,بحث واستبدال,ريبليس,replace,find and replace
Find & Select|D:goTo|الانتقال إلى|Go To|انتقال الى,روح لخليه,go to,goto
Find & Select|D:goToSpecial|انتقال خاص|Go To Special|انتقال خاص,تحديد الفاضي,go to special
"""),
("Insert", "الجداول", "Tables", """
PivotTable|H|الجدول المحوري|PivotTable|جدول محوري,محوري,بيفوت,بايفوت,بيفت تيبل,pivot,pivot table,pivottable,بيفوت تيبل,بايفوت تيبل
Table|H|إدراج جدول|Table|ادراج جدول,جدول,انسرت تيبل,table,insert table
"""),
("Insert", "الرسوم التوضيحية", "Illustrations", """
Insert a picture|P|صورة|Pictures|صوره,صور,ادراج صوره,بكتشر,insert picture,picture,pictures,image
Shapes|P|أشكال|Shapes|اشكال,شكل,مستطيل,دايره,سهم,شيبس,shapes,shape
Insert an icon|P|أيقونات|Icons|ايقونه,ايقونات,رموز صغيره,icons,icon
"""),
("Insert", "المخططات", "Charts", """
Recommended Charts|H|المخططات|Charts|مخطط,مخططات,رسم بياني,شارت,تشارت,قراف,جراف,chart,charts,graph
Sparklines|P|مخططات مصغرة|Sparklines|مخططات مصغره,سبارك لاين,رسم داخل الخليه,sparklines
"""),
("Insert", "عناصر", "Elements", """
Insert a slicer to filter a table|H|مقسم طريقة العرض|Slicer|سلايسر,مقسم,ازرار تصفيه,slicer
Insert checkboxes in the selected cells|H|خانة اختيار|Checkbox|خانه اختيار,مربع اختيار,تشك بوكس,checkbox
Insert Link|D:insertLink|رابط|Link|رابط,لينك,ارتباط تشعبي,هايبرلينك,link,hyperlink
New Comment|H|إدراج تعليق|Insert Comment|ادراج تعليق,كومنت,comment
Text Box|H|مربع نص|Text Box|مربع نص,تكست بوكس,text box
Header & Footer|D:headerFooter|الرأس والتذييل|Header & Footer|راس وتذييل,هيدر,فوتر,header,footer,header and footer
Insert an equation, or pick one from the gallery|P|معادلة رياضية|Equation|معادله رياضيه,رموز رياضيه,equation
Symbol|P|رمز|Symbol|رمز,رموز خاصه,سمبل,symbol
"""),
("Page Layout", "السمات", "Themes", """
Themes|P|السمات|Themes|سمات,ثيم,ثيمات,theme,themes
"""),
("Page Layout", "إعداد الصفحة", "Page Setup", """
Margins|P|الهوامش|Margins|هوامش,هامش,مارجن,margins,margin
Page Layout\\|Orientation|P|اتجاه الصفحة|Page Orientation|اتجاه الصفحه,بالعرض,بالطول,لاندسكيب,بورتريت,landscape,portrait,page orientation
Paper Size|P|حجم الورق|Size|حجم الورق,مقاس الورقه,a4,paper size
Print Area|P|ناحية الطباعة|Print Area|ناحيه الطباعه,منطقه الطباعه,برنت اريا,print area
Page Breaks|P|فواصل الصفحات|Breaks|فاصل صفحه,فواصل الصفحات,بيج بريك,page break
Print Titles|H|طباعة العناوين|Print Titles|طباعه العناوين,تكرار العنوان في الطباعه,print titles
Sheet Right-to-Left|H|الورقة من اليمين لليسار|Right-to-Left Sheet|من اليمين لليسار,اتجاه الشيت,قلب الورقه,right to left,rtl
Margins|D:pageSetup|إعداد الصفحة|Page Setup|اعداد الصفحه,اعدادات الطباعه,بيج سيت اب,page setup,print setup
"""),
("Formulas", "مكتبة الدوال", "Function Library", """
Insert Function (⇧F3)|D:insertFunction|إدراج دالة|Insert Function|ادراج داله,الدوال,قائمه المعادلات,فنكشن,function,insert function,fx
"""),
("Formulas", "الأسماء المعرّفة", "Defined Names", """
Name Manager|D:nameManager|إدارة الأسماء|Name Manager|اداره الاسماء,نيم مانجر,name manager,named ranges
Define Name|D:defineName|تعريف اسم|Define Name|تعريف اسم,سم النطاق,define name
Use in Formula|P|استخدام في الصيغة|Use in Formula|استخدام في الصيغه,use in formula
Create from Selection|H|إنشاء من التحديد|Create from Selection|انشاء اسماء من التحديد,create from selection
"""),
("Formulas", "تدقيق الصيغ", "Formula Auditing", """
Trace Precedents|H|تتبع السوابق|Trace Precedents|تتبع السوابق,من وين جا الرقم,trace precedents
Trace Dependents|H|تتبع التوابع|Trace Dependents|تتبع التوابع,trace dependents
Remove Arrows|H|إزالة الأسهم|Remove Arrows|ازاله الاسهم,شيل الاسهم,remove arrows
Show Formulas|H|إظهار الصيغ|Show Formulas|اظهار الصيغ,اظهار المعادلات,شوف المعادلات,show formulas,المعادلات,وريني المعادلات
Error Checking|P|تدقيق الأخطاء|Error Checking|تدقيق الاخطاء,فحص الاخطاء,error checking
Evaluate Formula|D:evaluateFormula|تقييم الصيغة|Evaluate Formula|تقييم الصيغه,تتبع حساب المعادله,evaluate formula
Watch Window|H|نافذة المراقبة|Watch Window|نافذه المراقبه,watch window
"""),
("Formulas", "الحساب", "Calculation", """
Calculation Options|P|خيارات الحساب|Calculation Options|خيارات الحساب,حساب يدوي,حساب تلقائي,calculation options
Calculate Now (F9)|H|احسب الآن|Calculate Now|احسب الان,اعاده الحساب,تحديث المعادلات,calculate now,recalculate
"""),
("Data", "إحضار البيانات", "Get Data", """
Import a text or CSV file|P|استيراد ملف نصي|Import Text/CSV|استيراد,استيراد بيانات,csv,استيراد csv,import csv,سي اس في,import,import data
"""),
("Data", "الفرز والتصفية", "Sort & Filter", """
Sort A to Z|H|فرز تصاعدي|Sort A to Z|فرز تصاعدي,ترتيب تصاعدي,من الالف للياء,sort a to z,ascending
Sort Z to A|H|فرز تنازلي|Sort Z to A|فرز تنازلي,ترتيب تنازلي,sort z to a,descending
Custom Sort|D:sort|فرز مخصص|Sort|فرز,ترتيب,فرز مخصص,سورت,sort,custom sort
Filter|C:data.filter|تصفية (فلتر)|Filter|تصفيه,فلتر,الفلتر,فلتره,filter,autofilter
Clear Filter|H|مسح التصفية|Clear Filter|مسح التصفيه,شيل الفلتر,الغاء الفلتر,clear filter,remove filter,مسح الفلتر,الغاء التصفيه
Reapply|H|إعادة تطبيق|Reapply|اعاده تطبيق الفلتر,reapply
Advanced Filter|D:advancedFilter|تصفية متقدمة|Advanced Filter|تصفيه متقدمه,فلتر متقدم,advanced filter
"""),
("Data", "أدوات البيانات", "Data Tools", """
Text to Columns|D:textToColumns|النص إلى أعمدة|Text to Columns|نص الى اعمده,تقسيم العمود,تكست تو كولمز,text to columns,split column
Flash Fill|H|التعبئة السريعة|Flash Fill|تعبئه سريعه,فلاش فل,flash fill
Remove Duplicates|D:removeDuplicates|إزالة التكرارات|Remove Duplicates|ازاله التكرارات,التكرارات,المكرر,دوبليكيت,duplicates,remove duplicates
Data Validation|P|التحقق من صحة البيانات|Data Validation|تحقق من صحه البيانات,التحقق,قائمه منسدله,دروب داون,فاليديشن,data validation,validation,drop down list
"""),
("Data", "توقعات", "Forecast", """
What-If Analysis|P|تحليل ماذا لو|What-If Analysis|تحليل ماذا لو,وات اف,what if
What-If Analysis|D:goalSeek|البحث عن الهدف|Goal Seek|البحث عن الهدف,قول سيك,goal seek
Forecast Sheet|H|ورقة التنبؤ|Forecast Sheet|تنبؤ,توقعات,فوركاست,forecast
"""),
("Data", "المخطط التفصيلي", "Outline", """
Group|H|تجميع|Group|تجميع الصفوف,تجميع الاعمده,جروب,group
Ungroup|H|فك التجميع|Ungroup|فك التجميع,انجروب,ungroup
Subtotal|D:subtotal|الإجمالي الفرعي|Subtotal|اجمالي فرعي,مجاميع فرعيه,سب توتال,subtotal
Data Analysis|H|تحليل البيانات|Data Analysis|تحليل البيانات,احصاء,data analysis
Solver|H|سولفر|Solver|سولفر,حل المساله,solver
"""),
("Review", "التدقيق", "Proofing", """
Spelling (F7)|D:spelling|تدقيق إملائي|Spelling|تدقيق املائي,املاء,سبيلنج,spelling,spell check
Workbook Statistics|H|إحصاءات المصنف|Workbook Statistics|احصاءات المصنف,workbook statistics
Check Accessibility|D:accessibility|فحص إمكانية الوصول|Check Accessibility|امكانيه الوصول,accessibility
"""),
("Review", "التعليقات", "Comments", """
New Comment|H|تعليق|New Comment|تعليق,اضف تعليق,new comment
Delete Comment|H|حذف التعليق|Delete Comment|حذف تعليق,delete comment
Comments pane|H|جزء التعليقات|Comments|التعليقات,عرض التعليقات,show comments,comments
Notes|P|الملاحظات|Notes|ملاحظه,ملاحظات,نوت,note,notes
"""),
("Review", "الحماية", "Protect", """
Protect Sheet|D:protectSheet|حماية الورقة|Protect Sheet|حمايه الورقه,احم الشيت,قفل الشيت,باسورد للورقه,protect sheet,lock sheet
Protect Workbook structure|H|حماية المصنف|Protect Workbook|حمايه المصنف,حمايه الملف,protect workbook
Allow Edit Ranges|H|السماح بتحرير النطاقات|Allow Edit Ranges|السماح بالتحرير,allow edit ranges
"""),
("View", "التكبير", "Zoom", """
Zoom…|D:zoom|تكبير وتصغير|Zoom|تكبير العرض,تصغير العرض,زوم,zoom
Zoom to 100%|H|100%|Zoom to 100%|حجم طبيعي,100,zoom 100
Zoom to Selection|H|تكبير للتحديد|Zoom to Selection|تكبير للتحديد,zoom to selection
"""),
("View", "النافذة", "Window", """
New Window|H|نافذة جديدة|New Window|نافذه جديده,new window
Arrange All|H|ترتيب الكل|Arrange All|ترتيب النوافذ,arrange all
Freeze Panes|P|تجميد الأجزاء|Freeze Panes|تجميد,تثبيت,تثبيت الصف,تثبيت العمود,تجميد الاجزاء,فريز,فريز بانز,freeze,freeze panes
Switch Windows|P|تبديل النوافذ|Switch Windows|تبديل النوافذ,switch windows
"""),
("Automate", "وحدات الماكرو", "Macros", """
Macros and scripts in this workbook (Alt+F8)|H|وحدات الماكرو|Macros|ماكرو,الماكروز,macro,macros
Write a macro step by step|H|ماكرو جديد|New Macro|ماكرو جديد,كتابه ماكرو,new macro,record macro
"""),
]

MORE = [
("Draw", "الرسم", "Draw", """
Draw with ink|H|قلم الرسم|Pen|قلم,رسم باليد,الرسم اليدوي,draw,pen,ink
Erase ink strokes|H|ممحاة الرسم|Ink Eraser|ممحاه,استيكه,eraser
Convert the last ink stroke to a shape|H|تحويل الرسم إلى شكل|Ink to Shape|تحويل الرسم لشكل,ink to shape
"""),
("Formulas", "مكتبة الدوال", "Function Library", """
Recently Used|P|المستخدمة مؤخرًا|Recently Used|دوال مستخدمه مؤخرا,recently used
Financial|P|دوال مالية|Financial Functions|دوال ماليه,داله القسط,financial functions,financial
Logical|P|دوال منطقية|Logical Functions|دوال منطقيه,داله اذا,logical,if function
Text|P|دوال النص|Text Functions|دوال النص,دوال نصيه,text functions
Date & Time|P|دوال التاريخ والوقت|Date & Time Functions|دوال التاريخ,دوال الوقت,date functions,date and time
Lookup & Reference|P|دوال البحث والمراجع|Lookup Functions|دوال البحث,في لوك اب,فلوكب,اكس لوك اب,vlookup,xlookup,lookup
Math & Trig|P|دوال الرياضيات|Math Functions|دوال الرياضيات,دوال رياضيه,math functions,trig
More Functions|P|دوال إضافية|More Functions|دوال اضافيه,دوال الاحصاء,more functions,statistical functions
"""),
("View", "إظهار", "Show", """
Ruler|H|المسطرة|Ruler|مسطره,ruler
Gridlines|H|خطوط الشبكة|Gridlines|خطوط الشبكه,اخفاء الشبكه,شبكه,قريد لاين,gridlines,grid lines
Formula Bar|H|شريط الصيغة|Formula Bar|شريط الصيغه,شريط المعادلات,formula bar
Headings|H|العناوين|Headings|عناوين الصفوف والاعمده,ارقام الصفوف,headings,headers
Display theme|H|الوضع الليلي والسمة|Dark Mode|الوضع الليلي,دارك مود,الوضع الداكن,المظهر,dark mode,light mode,dark theme
Interface size|H|حجم الواجهة|Interface Size|حجم الواجهه,تكبير الواجهه,interface size
Interface language|H|لغة الواجهة|Language|اللغه,لغه الواجهه,غير اللغه,عربي انجليزي,language,arabic english
"""),
("Table Design", "خيارات الجدول", "Table Options", """
Resize Table|H|تغيير حجم الجدول|Resize Table|تغيير حجم الجدول,resize table
Convert to Range|H|تحويل الجدول إلى نطاق|Convert to Range|تحويل لنطاق,الغاء الجدول,شيل التيبل,convert to range
Insert Slicer|H|مقسم للجدول|Table Slicer|مقسم الجدول,table slicer
More Table Styles|P|أنماط الجدول|Table Styles|انماط الجدول,الوان الجدول,تيبل ستايل,table styles
"""),
("Chart Design", "أدوات المخطط", "Chart Tools", """
Add Chart Element|P|عناصر المخطط|Add Chart Element|عناصر المخطط,وسيله ايضاح,تسميات البيانات,chart element,legend,data labels
Change Chart Type|P|تغيير نوع المخطط|Change Chart Type|تغيير نوع المخطط,غير نوع الشارت,chart type,change chart type
Switch Row/Column|H|تبديل الصف والعمود|Switch Row/Column|تبديل الصف والعمود,switch row column
Select Data|H|تحديد بيانات المخطط|Select Data|بيانات المخطط,select data
Edit chart title|H|عنوان المخطط|Chart Title|عنوان المخطط,عنوان الشارت,chart title
Delete chart|H|حذف المخطط|Delete Chart|حذف المخطط,امسح الشارت,delete chart
"""),
("Title", "أعلى النافذة", "Title bar", """
Save|N:Ctrl+S|حفظ|Save|حفظ,احفظ,سيف,save
Undo|N:Ctrl+Z|تراجع|Undo|تراجع,رجوع,انلو,اندو,undo
Redo|N:Ctrl+Y|إعادة|Redo|اعاده,ريدو,redo
"""),
]

# The File tab: (page, Arabic, English, synonyms)
FILE = [
("home", "قائمة ملف", "File", "ملف,قائمه ملف,فايل,file menu"),
("new", "ملف جديد", "New", "ملف جديد,مصنف جديد,new file,new workbook"),
("open", "فتح ملف", "Open", "فتح ملف,افتح ملف,open file"),
("saveas", "حفظ باسم", "Save As", "حفظ باسم,حفظ نسخه,سيف از,save as"),
("print", "طباعة", "Print File", "طباعه,طابعه,برنت,اطبع,print"),
("export", "تصدير PDF", "Export PDF", "تصدير,بي دي اف,pdf,export,export pdf"),
("info", "معلومات الملف", "File Info", "معلومات الملف,خصائص الملف,file info,properties"),
("options", "الخيارات", "Options", "خيارات,اعدادات,الاعدادات,اوبشنز,سيتنج,options,settings"),
]


# Words borrowed from English, and how the Gulf writes their sounds: ش as ج or تش, ك as گ, ق or ج.
BORROWED = ["شارت", "تشارت", "شيت", "كوندشنال", "كونديشنال", "سلايسر", "بيفوت", "بايفوت", "تيبل", "فلتر", "بوردر", "فورمات", "ميرج",
            "سورت", "ستايل", "كلر", "فونت", "شيبس", "تشك", "بكتشر", "جراف", "قراف", "جروب", "انجروب", "لينك", "كومنت", "ماكرو", "كرنسي", "زوم", "سمبل"]
SWAPS = {"ش": ["ج", "تش"], "تش": ["ج", "ش"], "ك": ["ق"], "ج": ["ق", "غ"], "ق": ["ج"]}


def spellings(word):
    out = set()
    for sound, others in SWAPS.items():
        if sound in word and not (sound == "ش" and "تش" in word):
            out.update(word.replace(sound, other, 1) for other in others)
    return out


def gulf(synonyms):
    said = synonyms.split(",")
    for phrase in list(said):
        for word in phrase.split():
            if word in BORROWED:
                said.extend(phrase.replace(word, other) for other in sorted(spellings(word)))
    return ",".join(dict.fromkeys(said))


def rows():
    out = []
    for tab, gar, gen, lines in GROUPS + MORE:
        for line in lines.strip().split("\n"):
            parts = line.replace("\\|", "\x00").split("|")
            anchor, opening, ar, en, syn = (p.replace("\x00", "|") for p in parts)
            out.append([tab, gar, gen, anchor, opening, ar, en, gulf(syn)])
    for page, ar, en, syn in FILE:
        out.append(["File", "ملف", "File", "", "B:" + page, ar, en, syn])
    names = [r[6] for r in out]
    assert len(names) == len(set(names)), sorted({n for n in names if names.count(n) > 1})
    return out


if __name__ == "__main__":
    import io, os
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "crates", "ui-egui", "src", "advisor", "tools.tsv")
    with io.open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("".join("\t".join(r) + "\n" for r in rows()))
    print(len(rows()), "tools")
