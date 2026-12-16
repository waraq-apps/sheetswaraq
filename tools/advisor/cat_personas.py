"""The everyday and expert persona studies (two markdown tables) folded into the catalogue.

Each row either adds its phrases to an action that already does the job (MERGE), becomes a new
action Sheets can run (RUN), or becomes a guide: the steps to do it by hand, honestly marked
planned when Sheets has no single command for it."""
import os
import re

from catalogue_base import *

FILES = ["sheets-personas-everyday.md", "sheets-personas-expert.md"]


def pairs(text):
    return dict(item.split(":") for item in text.split())


# persona id : catalogue id that already does it
MERGE = pairs("""
b_add_row:insert_row b_add_col:insert_column b_widen_col:autofit_columns b_hash_hash:autofit_columns b_save_file:save_file b_open_file:open_file
b_new_book:new_file b_undo_oops:undo_last b_drag_fill:fill_down b_bold_color:bold b_borders:borders_all b_align_center:align_center
b_simple_sum:sum_column b_rename_sheet:sheet_rename b_add_sheet:sheet_new b_find_text:find_text b_print_quick:print_now b_print_fit:print_fit_page
b_move_around:go_to_cell b_scroll_lost:freeze_header b_text_cut_off:wrap_text b_number_zero:leading_zeros b_first_table:format_as_table
st_grade_letter:grade_letter st_basic_stats:descriptive_stats qs_rounding_rules:round_numbers st_exam_countdown:days_until st_lookup_names:lookup_value t_rank_students:rank_values t_top_n:filter_top
t_pass_fail:if_condition t_grade_letter_ar:grade_letter t_absence_alert:color_greater_than t_missing_marks:color_blanks t_grade_limits:validate_number
o_late_minutes:late_minutes o_overtime:overtime o_clean_names:trim_spaces o_phone_format:check_phone o_follow_up_due:color_overdue
o_timesheet_total:duration_format s_hijri_gregorian:hijri_date s_dup_guests:highlight_duplicates s_task_reminder:color_expiring
hr_leave_days:working_days hr_service_years:service_years hr_iban_check:check_iban hr_id_expiry:expiry_status hr_contract_end:add_months
hr_age_nationality:age_from_date sa_target_achieve:percentage_of sa_discount:discount_percent sa_margin:profit_margin sh_vat_from_total:vat_remove
sh_reorder_alert:color_less_than sh_expiry_alert:expiry_status sh_price_markup:increase_percent pm_duration:days_between
pm_end_from_duration:due_date pm_deadline_flag:color_overdue pm_progress_bar:data_bars m_sparkline:sparklines m_export_pdf:export_pdf
m_forecast_simple:forecast m_protect_share:protect_sheet m_dept_summary:summary_by_group pr_cheapest_flag:color_less_than
pr_payment_due:due_date pr_contract_end:expiry_status pr_supplier_dup:highlight_duplicates pr_spend_by_vendor:summary_by_group
hh_zakat:ac_zakat_nisab_personal hh_loan_payment:loan_payment hh_category_sum:summary_by_group fa_loan_pmt:loan_payment
fa_goal_seek:goal_seek fa_solver:solver da_normalize_ar:normalize_arabic da_describe_stats:descriptive_stats da_correlation:correlation
da_histogram:chart_histogram da_running_total:running_total da_sample_split:shuffle_rows e_arabic_digits_calc:arabic_digits_to_western
e_import_csv:import_csv e_cell_lock:lock_cells e_formula_not_calc:hide_formulas_view e_not_updating:auto_calc e_sum_zero:text_to_number
bi_slicer:slicer_add bi_sparkline_line:sparklines bi_combo_chart:chart_combo bi_waterfall:chart_waterfall bi_funnel:chart_funnel
bi_heatmap:color_scale bi_brand_theme:theme_change bi_print_pdf:export_pdf pg_named_range:define_name pg_name_manager_cleanup:name_manager
pg_manual_calc:manual_calc pg_bulk_to_values:formulas_to_values pg_macro_record:macro_record pg_macro_edit:macro_list
au_tickmarks:add_comment fa_scenario_manager:scenarios fa_sens_1d:data_table hr_eosb_saudi:gratuity ac_eosb:gratuity
hr_gosi:gosi_employee ac_petty_cash:o_petty_cash ac_leave_balance:hr_leave_balance ac_aging_buckets:aging_buckets
sa_receivable_aging:aging_buckets da_unique_count:count_unique da_regression:data_analysis da_ttest_ab:data_analysis
e_import_web:clean_text e_import_whatsapp:split_column e_date_swap:fix_dates sa_best_product:summary_by_group sa_region_summary:summary_by_group
sa_sales_by_month:chart_line hr_headcount:summary_by_group t_class_average:average_column t_absence_count:countif
""")

SUM_UP = builtin("summary")

# persona id : what Sheets does for it
RUN = {
    "b_delete_vs_clear": options(("مسح المحتوى فقط", "Clear contents only", [step("edit.clearContents", range="{sel}")]),
                                 ("مسح التنسيق فقط", "Clear formatting only", [step("edit.clearFormats", range="{sel}")]),
                                 ("مسح الكل", "Clear everything", [step("edit.clearAll", range="{sel}")])),
    "b_copy_paste": options(("نسخ", "Copy", [step("edit.copy")]), ("قص", "Cut", [step("edit.cut")])),
    "st_percent_survey": formula('=IFERROR(COUNTIF({body$:a},{a}{r})/COUNTA({body$:a}),0)', "النسبة", "Share", params=[column("a", "أي عمود إجابات؟", "Which answers column?")], fmt="0%"),
    "t_grade_total": builtin("totals"),
    "t_bonus_marks": formula("=MIN({a}{r}+{n},{m})", "بعد الدرجات الإضافية", "With bonus", params=[column("a", "عمود الدرجة؟", "Score column?", "number"), number("n", "كم أضيف؟", "Add how much?", (2, 3, 5)), number("m", "الحد الأعلى؟", "Cap?", (20, 40, 100))]),
    "hr_allowances": formula("={a}{r}*{n}/100", "البدل", "Allowance", params=[column("a", "عمود الأساسي؟", "Basic salary column?", "number"), number("n", "كم النسبة %؟", "What percent?", (25, 10))], fmt="#,##0.00"),
    "hr_net_salary": formula("={a}{r}-{b}{r}", "الصافي", "Net", params=[column("a", "عمود الإجمالي؟", "Gross column?", "number"), column("b", "عمود الخصومات؟", "Deductions column?", "number")], fmt="#,##0.00"),
    "hr_deductions": formula("=ROUND({a}{r}/30*{b}{r},2)", "الخصم", "Deduction", params=[column("a", "عمود الراتب؟", "Salary column?", "number"), column("b", "عمود أيام الغياب؟", "Absent days column?", "number")], fmt="#,##0.00"),
    "sa_commission": formula("={a}{r}*{n}/100", "العمولة", "Commission", params=[column("a", "عمود المبيعات؟", "Sales column?", "number"), number("n", "نسبة العمولة %؟", "Commission %?", (2, 5, 10))], fmt="#,##0.00"),
    "da_approx_tiers": builtin("lookup"),
    "fa_cagr": formula("=IFERROR(({b}{r}/{a}{r})^(1/{n})-1,\"\")", "النمو السنوي المركب", "CAGR", params=[column("a", "قيمة البداية؟", "Start value?", "number"), column("b", "قيمة النهاية؟", "End value?", "number"), number("n", "كم سنة؟", "Years?", (3, 5, 10))], fmt="0.0%"),
    "fa_moving_average": formula("=IFERROR(AVERAGE(OFFSET({a}{r},1-{n},0,{n},1)),\"\")", "متوسط متحرك", "Moving average", params=[column("a", "أي عمود؟", "Which column?", "number"), number("n", "على كم فترة؟", "Window?", (3, 6, 12))], fmt="#,##0.00"),
    "fa_npv": formula("=NPV({n}/100,{body:a})", "صافي القيمة الحالية", "NPV", place="cell", params=[column("a", "عمود التدفقات؟", "Cash flow column?", "number"), number("n", "معدل الخصم %؟", "Discount rate %?", (8, 10, 12))], fmt="#,##0.00"),
    "fa_irr": formula("=IRR({body:a})", "العائد الداخلي", "IRR", place="cell", params=[column("a", "عمود التدفقات (أولها الاستثمار بالسالب)؟", "Cash flows (investment first, negative)?", "number")], fmt="0.0%"),
    "fa_break_even": formula("=ROUNDUP({amount}/({n}-{m}),0)", "نقطة التعادل (وحدة)", "Break-even units", place="cell", params=[number("amount", "التكاليف الثابتة؟", "Fixed costs?"), number("n", "سعر الوحدة؟", "Unit price?"), number("m", "التكلفة المتغيرة للوحدة؟", "Variable cost per unit?")]),
    "fa_effective_rate": formula("=EFFECT({n}/100,{m})", "المعدل الفعلي", "Effective rate", place="cell", params=[number("n", "المعدل الاسمي %؟", "Nominal rate %?", (3, 5, 7)), number("m", "عدد مرات التركيب في السنة؟", "Periods per year?", (12, 4))], fmt="0.00%"),
    "fa_forecast_linear": cmd("data.forecastSheet", {"range": "{range}"}),
    "da_percentile_quartile": formula("=PERCENTRANK.INC({body$:a},{a}{r})", "المئين", "Percentile", params=[column("a", "أي عمود؟", "Which column?", "number")], fmt="0%"),
    "da_outliers_z": formula('=IF(ABS(({a}{r}-AVERAGE({body$:a}))/STDEV.S({body$:a}))>{n},"شاذ","")', "قيمة شاذة", "Outlier", params=[column("a", "أي عمود؟", "Which column?", "number"), number("n", "العتبة بالانحراف المعياري؟", "Threshold?", (2, 3))]),
    "da_outliers_iqr": formula('=IF(OR({a}{r}<QUARTILE.INC({body$:a},1)-1.5*(QUARTILE.INC({body$:a},3)-QUARTILE.INC({body$:a},1)),{a}{r}>QUARTILE.INC({body$:a},3)+1.5*(QUARTILE.INC({body$:a},3)-QUARTILE.INC({body$:a},1))),"شاذ","")', "قيمة شاذة", "Outlier", params=[column("a", "أي عمود؟", "Which column?", "number")]),
    "da_scale_normalize": formula("=IFERROR(({a}{r}-MIN({body$:a}))/(MAX({body$:a})-MIN({body$:a})),0)", "من 0 إلى 1", "Scaled", params=[column("a", "أي عمود؟", "Which column?", "number")], fmt="0.00"),
    "da_sort_dynamic": formula("=SORT({range_data},1,1)", "مرتب", "Sorted", place="cell"),
    "da_unpivot": guide("هذا التحويل يحتاج دالة TOCOL: اكتب =TOCOL على نطاق القيم|كرر عمود الأسماء بجانبه بدالة CHOOSECOLS أو INDEX", "Use TOCOL on the value block|Repeat the names beside it with INDEX", True),
    "da_missing_values": cmd("home.conditionalFormat", {"range": "{body_range}", "rule": {"type": "blanks", "style": {"fill": "#FFF2CC"}}}),
    "au_round_amounts": cmd("home.conditionalFormat", {"range": "{body:a}", "rule": {"type": "expression", "formula": "AND({a}{row1}<>0,MOD({a}{row1},1000)=0)", "preset": "yellowFillDarkYellowText"}}, params=[column("a", "عمود المبالغ؟", "Amount column?", "number")]),
    "au_below_threshold": cmd("home.conditionalFormat", {"range": "{body:a}", "rule": {"type": "expression", "formula": "AND({a}{row1}<{n},{a}{row1}>={n}*0.95)", "preset": "lightRedFillDarkRedText"}}, params=[column("a", "عمود المبالغ؟", "Amount column?", "number"), number("n", "حد الصلاحية؟", "Approval limit?", (5000, 10000, 50000))]),
    "au_weekend_postings": cmd("home.conditionalFormat", {"range": "{body:a}", "rule": {"type": "expression", "formula": "WEEKDAY({a}{row1})>5", "preset": "lightRedFillDarkRedText"}}, params=[column("a", "عمود التاريخ؟", "Date column?", "date")]),
    "au_random_sample": formula("=TAKE(SORTBY({range_data},RANDARRAY(ROWS({range_data}))),{n})", "عينة", "Sample", place="cell", params=[number("n", "حجم العينة؟", "Sample size?", (10, 25, 60))]),
    "au_dup_payments": cmd("home.conditionalFormat", {"range": "{body:a}", "rule": {"type": "duplicate", "preset": "lightRedFillDarkRedText"}}, params=[column("a", "أفحص التكرار بأي عمود (رقم الفاتورة أو المبلغ)؟", "Check repeats in which column?")]),
    "au_systematic_sample": formula('=IF(MOD(ROW(),{n})=0,"عينة","")', "العينة", "Sample", params=[number("n", "كل كم صف؟", "Every how many rows?", (5, 10, 20))]),
    "da_filter_dynamic": builtin("filter"),
    "da_group_by": SUM_UP,
        "pg_dependent_dropdown": dialog("dataValidation"),
    "pg_dynamic_list_source": dialog("dataValidation"),
    "pg_protect_formulas": dialog("protectSheet"),
    "pg_trace_precedents": cmd("formulas.tracePrecedents"),
    "pg_trace_dependents": cmd("formulas.traceDependents"),
    "bi_kpi_status_icons": cmd("home.conditionalFormat", {"range": "{body:a}", "rule": {"type": "iconSet", "set": "3TrafficLights1"}}, params=[column("a", "عمود المؤشر؟", "Indicator column?", "number")]),
    "bi_pivot_chart": cmd("insert.pivotChart"),
    "qs_round_up_pack": formula("=CEILING({a}{r},{n})", "بعد التقريب", "Rounded up", params=[column("a", "عمود الكمية؟", "Quantity column?", "number"), number("n", "حجم العبوة أو الطول؟", "Pack size?", (6, 12, 25))]),
    "qs_waste_factor": formula("={a}{r}*(1+{n}/100)", "مع الهدر", "With waste", params=[column("a", "عمود الكمية؟", "Quantity column?", "number"), number("n", "نسبة الهدر %؟", "Waste %?", (3, 5, 10))]),
    "qs_retention": formula("=ROUND({a}{r}*{n}/100,2)", "المحتجز", "Retention", params=[column("a", "عمود قيمة المستخلص؟", "Valuation column?", "number"), number("n", "نسبة الحجز %؟", "Retention %?", (5, 10))], fmt="#,##0.00"),
    "qs_vat_boq": builtin("vatColumns"),
    "qs_rebar_weight": formula("=ROUND({a}{r}^2/162*{b}{r}*{c}{r},2)", "الوزن (كجم)", "Weight (kg)", params=[column("a", "عمود القطر (مم)؟", "Diameter column (mm)?", "number"), column("b", "عمود الطول (م)؟", "Length column (m)?", "number"), column("c", "عمود العدد؟", "Count column?", "number")]),
    "sh_vat_quarter": builtin("summary"),
    "ac_trial_balance_check": formula("=SUM({body:a})-SUM({body:b})", "فرق الميزان", "Balance difference", place="cell", params=[column("a", "عمود المدين؟", "Debit column?", "number"), column("b", "عمود الدائن؟", "Credit column?", "number")], fmt="#,##0.00"),
    "ac_depr_straight": formula("=SLN({a}{r},{b}{r},{n})", "الإهلاك السنوي", "Yearly depreciation", params=[column("a", "عمود التكلفة؟", "Cost column?", "number"), column("b", "عمود قيمة الخردة؟", "Salvage column?", "number"), number("n", "العمر بالسنوات؟", "Life in years?", (3, 5, 10))], fmt="#,##0.00"),
    "ac_invoice_seq_gaps": formula("=IFERROR(FILTER(SEQUENCE(MAX({body:a})-MIN({body:a})+1,1,MIN({body:a})),COUNTIF({body:a},SEQUENCE(MAX({body:a})-MIN({body:a})+1,1,MIN({body:a})))=0),\"لا ثغرات\")", "أرقام مفقودة", "Missing numbers", place="cell", params=[column("a", "عمود رقم الفاتورة؟", "Invoice number column?", "number")]),
}

EXPLAIN = {
    "e_na_fix": ("القيمة غير موجودة في نطاق البحث|تأكد من المسافات والأرقام النصية، أو لف الصيغة بـ IFERROR", "The value is not in the lookup range|Check spaces and text numbers, or wrap with IFERROR"),
    "e_value_fix": ("في العملية نص بدل رقم|حوّل الأرقام النصية وأزل المسافات", "Text where a number is needed|Convert text numbers and trim spaces"),
    "e_ref_fix": ("الصيغة تشير إلى خلية محذوفة|تراجع عن الحذف أو أعد كتابة المرجع", "The formula points at a deleted cell|Undo the deletion or retype the reference"),
    "e_name_fix": ("اسم دالة أو نطاق غير معروف|راجع الإملاء وضع النصوص بين علامتي تنصيص", "Unknown function or name|Check spelling and quote text"),
    "e_div_fix": ("القسمة على صفر أو خلية فاضية|استعمل IFERROR أو تحقق من المقام", "Division by zero or an empty cell|Use IFERROR or test the divisor"),
    "e_null_num_fix": ("#NUM! رقم غير ممكن و #NULL! تقاطع نطاقين بمسافة|راجع القيم والفواصل", "#NUM! is an impossible number, #NULL! a space between ranges|Check values and separators"),
    "e_circular": ("الصيغة تعتمد على نفسها|أخرج خلية النتيجة من النطاق", "The formula depends on itself|Take the result cell out of the range"),
}


def read_rows(folder):
    for name in FILES:
        path = os.path.join(folder, name)
        for line in open(path, encoding="utf-8"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) == 7 and re.fullmatch(r"[a-z]+_[a-z0-9_]+", cells[0]):
                yield cells


def phrases(text, separator):
    return [p.strip(" ؟?") for p in text.split(separator) if p.strip(" ؟?")]


def add_personas(folder):
    by_id = {a["id"]: a for a in ACTIONS}
    later = []
    for ident, _level, what, arabic, english, question, path in read_rows(folder):
        ar, en = phrases(arabic, "·"), phrases(english, ";")
        if ident in MERGE:
            later.append((MERGE[ident], ar, en))
            continue
        title = re.sub(r"\s*\((خليجي)\)", "", what).strip()
        title_en = (en[0][:1].upper() + en[0][1:]) if en else ident
        if ident in RUN:
            run = RUN[ident]
        else:
            if ident in EXPLAIN:
                steps_ar, steps_en = EXPLAIN[ident]
                run = guide(steps_ar, steps_en)
            else:
                q = question.replace("|", "/")
                p = path.replace("|", "/")
                run = guide("%s|%s|الأداة أو الصيغة: %s" % (title, q, p), "%s|Tool or formula: %s" % (title_en, p), True)
        if ident in EXPLAIN:
            code = {"e_na_fix": "#N/A", "e_value_fix": "#VALUE", "e_ref_fix": "#REF", "e_name_fix": "#NAME", "e_div_fix": "#DIV/0", "e_null_num_fix": "#NUM"}.get(ident)
            if code:
                ar, en = ar + ["ليش يطلع " + code], en + ["why " + code, code + " error"]
        A(ident, title, title_en, "|".join(ar + [title]), "|".join(en or [title_en]), run)
        by_id[ident] = ACTIONS[-1]
    for target, ar, en in later:
        action = by_id[target]
        action["ar"] += [p for p in ar if p not in action["ar"]]
        action["en"] += [p for p in en if p not in action["en"]]
