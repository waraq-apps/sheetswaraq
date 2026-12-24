//! SheetsWaraq's icons, all from the Waraq family's shared set (`waraq-icons`): one coloured
//! drawing per command, the same in every Waraq app, hand-drawn at 16, 20, 24 and 32 px, with a
//! light and a dark version and right-to-left mirroring for the icons that point somewhere.
//! Each drawing is rasterised once per size, theme and direction and kept as a texture.

use std::collections::HashMap;

use egui::{Color32, ColorImage, Context, Painter, Rect, TextureHandle, TextureOptions, pos2, vec2};

use crate::theme::Tokens;

/// The glyph on a Function Library book ([`Icon::FnBook`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FnGlyph {
    /// Recently Used: a star.
    Star,
    /// Financial: a stack of coins.
    Coins,
    /// Logical: a question mark.
    Question,
    /// Text: a letter.
    Letter,
    /// Date & Time: a clock face.
    Clock,
    /// Lookup & Reference: a magnifier.
    Magnifier,
    /// Math & Trig: theta.
    Theta,
    /// More Functions: three dots.
    Dots,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Paste,
    Cut,
    Copy,
    Brush,
    Bold,
    Italic,
    Underline,
    Strike,
    Borders,
    BorderAll,
    BorderNone,
    BorderOutside,
    BorderThick,
    Fill,
    FontColor,
    AlignTop,
    AlignMiddle,
    AlignBottom,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Orientation,
    IndentDec,
    IndentInc,
    Wrap,
    Merge,
    Currency,
    Percent,
    Comma,
    DecInc,
    DecDec,
    CondFormat,
    FormatTable,
    CellStyles,
    Insert,
    Delete,
    Format,
    Sum,
    FillDown,
    Eraser,
    SortFilter,
    Find,
    Undo,
    Redo,
    Save,
    Home,
    More,
    Chevron,
    ChevronUp,
    Close,
    Check,
    Fx,
    Plus,
    Left,
    Right,
    Normal,
    PageLayout,
    PageBreak,
    Minus,
    Table,
    PivotTable,
    Chart,
    ChartBar,
    ChartLine,
    ChartPie,
    ChartScatter,
    Picture,
    Shapes,
    Link,
    Comment,
    /// The AI assistants.
    Sparkle,
    Note,
    TextBox,
    WordArt,
    Symbol,
    /// An equation: a radical sign over an italic x.
    Equation,
    Sparkline,
    Checkbox,
    /// A form button with a pointer.
    Button,
    /// A form slider (scroll bar).
    Slider,
    /// A form spin button.
    Spin,
    Function,
    Name,
    Trace,
    Calc,
    Filter,
    SortAsc,
    SortDesc,
    Duplicates,
    TextColumns,
    Validation,
    Group,
    Ungroup,
    Subtotal,
    Lock,
    Spell,
    Freeze,
    Zoom,
    Gridlines,
    Theme,
    Margins,
    Orient,
    SheetRtl,
    Paper,
    PrintArea,
    Script,
    Pen,
    Share,
    Search,
    Settings,
    /// The account: head and shoulders.
    Person,
    /// The licence: a key.
    Key,
    /// The keyboard shortcuts: a keyboard.
    Keyboard,
    /// The update control: two arrows chasing each other.
    Update,
    /// Light/dark appearance: a circle, its right half filled.
    Appearance,
    Sheet,
    /// All Sheets navigator next to the sheet tabs: a list of rows with a bullet each.
    SheetList,
    Book,
    Folder,
    /// A book with a coloured spine and a category glyph (Formulas › Function Library). The
    /// spine and glyph take the accent colour of [`paint_accent`].
    FnBook(FnGlyph),
    /// Header & Footer: a page with its top / bottom band marked.
    Header,
    Footer,
    PageNumber,
    PageCount,
    Calendar,
    Clock,
    FileName,
    /// File › Backstage navigation (line art, drawn in the navigation colour).
    Back,
    NewFile,
    OpenFolder,
    Info,
    Print,
    /// Quick Analysis: a small table with a spark.
    QuickAnalysis,
    /// A macro: a script page with a run arrow.
    Macro,
    /// Record Macro: a ring around the recording dot.
    Record,
    /// Use Relative References: a cell and an arrow to a cell offset from it.
    Relative,
    /// A reference box's button: shrink the window to the box (Collapse) or restore it (Expand).
    Collapse,
    Expand,
    /// The macro debugger's Run: a play triangle.
    Play,
    /// Step: an arrow down onto a line.
    Step,
    /// Continue: a bar and a play triangle.
    Continue,
    /// Run to Here: an arrow to a marked line.
    RunTo,
    /// Stop: a square.
    StopSquare,
    /// Increase Font Size: a large A with an up mark.
    Grow,
    /// Decrease Font Size: a small A with a down mark.
    Shrink,
    /// Select Objects: a lasso.
    Lasso,
    /// Ink to Shape.
    InkToShape,
    /// A pen of the Draw tab, shown in its ink colour.
    Ink(Color32),
    /// Highlighter.
    Highlighter,
    /// Check Accessibility.
    Accessibility,
    /// Allow Edit Ranges: an open lock.
    Unlock,
    /// Action Journal: a clock with a back arrow.
    History,
    /// Agent Control: a sparkle.
    Sparkle,
    /// New Macro (and Rename): a pencil on a page.
    EditMacro,
    /// Insert Sheet Rows.
    InsertAbove,
    /// Insert Sheet Columns.
    InsertLeft,
    /// Row Height.
    RowHeight,
    /// AutoFit.
    Autofit,
    /// Replace.
    Replace,
    /// Clear Formats.
    ClearFormat,
    /// Hide.
    EyeOff,
    /// Unhide.
    Eye,
    /// Light mode: a sun (the theme button while the interface is dark).
    LightMode,
    /// Highlight Cells Rules.
    Highlight,
    /// Manage Rules.
    Rules,
    /// Circle Invalid Data.
    HighlightFields,
    /// An envelope paper size.
    Envelope,
    /// Margins › Normal.
    MarginsNormal,
    /// Margins › Wide.
    MarginsWide,
    /// Margins › Narrow.
    MarginsNarrow,
    /// Margins › Custom Margins….
    MarginsCustom,
    /// Orientation › Portrait.
    PagePortrait,
    /// Orientation › Landscape.
    PageLandscape,
    /// Data Validation › Circle Invalid Data.
    CircleInvalid,
    /// Data Validation › Clear Validation.
    ClearValidation,
    /// Pictures › Place in Cell.
    PlaceInCell,
    /// Pictures › Place over Cells.
    PlaceOverCells,
    // waraq-icons v1.6.0: the menu items' own drawings.
    Export,
    ExportCsv,
    ExportHtml,
    PasteValues,
    PasteFormulas,
    PasteFormatting,
    PasteTranspose,
    PasteLink,
    PasteSpecial,
    FromClipboard,
    InsertSheet,
    DeleteRows,
    DeleteColumns,
    DeleteSheet,
    AutofitRowHeight,
    AutofitColumnWidth,
    ColumnWidth,
    DefaultWidth,
    RenameSheet,
    MoveCopySheet,
    CustomSort,
    ReapplyFilter,
    ClearFilter,
    ClearAll,
    ClearContents,
    ClearComments,
    ClearHyperlinks,
    FillRight,
    FillLeft,
    FillUp,
    FillSeries,
    FlashFill,
    MergeAcross,
    UnmergeCells,
    FreezeTopRow,
    FreezeFirstColumn,
    UnfreezePanes,
    ClearPrintArea,
    RemovePageBreak,
    ResetPageBreaks,
    ShowHideNote,
    ConvertToComments,
    CfHighlightCells,
    CfTopBottom,
    CfDataBars,
    CfColorScales,
    CfIconSets,
    CfNewRule,
    CfClearRules,
    CfManageRules,
    CfGreaterThan,
    CfLessThan,
    CfBetween,
    CfEqualTo,
    CfTextContains,
    CfDateOccurring,
    CfDuplicateValues,
    CfTop10Items,
    CfTop10Percent,
    CfBottom10Items,
    CfBottom10Percent,
    CfAboveAverage,
    CfBelowAverage,
    AngleCounterclockwise,
    AngleClockwise,
    RotateTextUp,
    RotateTextDown,
    HorizontalText,
    TextStacked,
    GoTo,
    GoToSpecial,
    SelectConstants,
    GoalSeek,
    ScenarioManager,
    DataTableWhatif,
    FromTextCsv,
}


/// The shared set's id for each icon. The match has no catch-all, so a new icon cannot be added
/// without a drawing from the set: no icon is drawn by the app itself.
pub fn shared_id(icon: Icon) -> &'static str {
    match icon {
        Icon::Paste => "paste",
        Icon::Cut => "cut",
        Icon::Copy => "copy",
        Icon::Brush => "painter",
        Icon::Bold => "bold",
        Icon::Italic => "italic",
        Icon::Underline => "underline",
        Icon::Strike => "strike",
        Icon::Borders => "borders",
        Icon::BorderAll => "border_all",
        Icon::BorderNone => "border_none",
        Icon::BorderOutside => "border_outside",
        Icon::BorderThick => "border_thick",
        Icon::Fill => "shading",
        Icon::FontColor => "font_color",
        Icon::AlignTop => "align_top",
        Icon::AlignMiddle => "align_middle",
        Icon::AlignBottom => "align_bottom",
        Icon::AlignLeft => "align_start",
        Icon::AlignCenter => "align_center",
        Icon::AlignRight => "align_end",
        Icon::Orientation => "text_direction",
        Icon::IndentDec => "outdent",
        Icon::IndentInc => "indent",
        Icon::Wrap => "wrap_text",
        Icon::Merge => "merge",
        Icon::Currency => "currency",
        Icon::Percent => "percent",
        Icon::Comma => "comma",
        Icon::DecInc => "dec_inc",
        Icon::DecDec => "dec_dec",
        Icon::CondFormat => "cond_format",
        Icon::FormatTable => "format_table",
        Icon::CellStyles => "cell_styles",
        Icon::Insert => "insert",
        Icon::Delete => "delete",
        Icon::Format => "format",
        Icon::Sum => "sum",
        Icon::FillDown => "fill_down",
        Icon::Eraser => "eraser",
        Icon::SortFilter => "sort",
        Icon::Find => "find",
        Icon::Undo => "undo",
        Icon::Redo => "redo",
        Icon::Save => "save",
        Icon::Home => "home",
        Icon::More => "more",
        Icon::Chevron => "chevron",
        Icon::ChevronUp => "chevron_up",
        Icon::Close => "close",
        Icon::Check => "check",
        Icon::Fx => "formula",
        Icon::Plus => "add",
        Icon::Left => "chevron_left",
        Icon::Right => "chevron_right",
        Icon::Normal => "normal",
        Icon::PageLayout => "print_layout",
        Icon::PageBreak => "page_break",
        Icon::Minus => "minus",
        Icon::Table => "table",
        Icon::PivotTable => "pivot_table",
        Icon::Chart => "chart",
        Icon::ChartBar => "chart_bar",
        Icon::ChartLine => "chart_line",
        Icon::ChartPie => "chart_pie",
        Icon::ChartScatter => "chart_scatter",
        Icon::Picture => "picture",
        Icon::Shapes => "shape",
        Icon::Link => "link",
        Icon::Comment => "comment",
        Icon::Sparkle => "sparkle",
        Icon::Note => "note",
        Icon::TextBox => "textbox",
        Icon::WordArt => "word_art",
        Icon::Symbol => "symbol",
        Icon::Equation => "equation",
        Icon::Sparkline => "sparkline",
        Icon::Checkbox => "cc_check_box",
        Icon::Button => "button",
        Icon::Slider => "slider",
        Icon::Spin => "spin",
        Icon::Function => "fn_book",
        Icon::Name => "name",
        Icon::Trace => "trace",
        Icon::Calc => "calc",
        Icon::Filter => "filter",
        Icon::SortAsc => "sort",
        Icon::SortDesc => "sort_desc",
        Icon::Duplicates => "duplicates",
        Icon::TextColumns => "text_columns",
        Icon::Validation => "validation",
        Icon::Group => "group",
        Icon::Ungroup => "ungroup",
        Icon::Subtotal => "subtotal",
        Icon::Lock => "lock",
        Icon::Spell => "spelling",
        Icon::Freeze => "freeze",
        Icon::Zoom => "zoom",
        Icon::Gridlines => "gridlines",
        Icon::Theme => "themes",
        Icon::Margins => "margins",
        Icon::Orient => "orientation",
        Icon::SheetRtl => "sheet_rtl",
        Icon::Paper => "paper",
        Icon::PrintArea => "print_area",
        Icon::Script => "macros",
        Icon::Pen => "pencil",
        Icon::Share => "share",
        Icon::Search => "find",
        Icon::Settings => "settings",
        Icon::Person => "user",
        Icon::Key => "key",
        Icon::Keyboard => "keyboard",
        Icon::Update => "refresh",
        Icon::Appearance => "dark_mode",
        Icon::Sheet => "sheet",
        Icon::SheetList => "sheet_list",
        Icon::Book => "book",
        Icon::Folder => "folder",
        // Excel tells the Function Library's books apart by their category, so each takes the
        // set's icon for that category.
        Icon::FnBook(g) => match g {
            FnGlyph::Star => "star",
            FnGlyph::Coins => "currency",
            FnGlyph::Question => "help",
            FnGlyph::Letter => "add_text",
            FnGlyph::Clock => "clock",
            FnGlyph::Magnifier => "find",
            FnGlyph::Theta => "sum",
            FnGlyph::Dots => "fn_book",
        },
        Icon::Header => "header",
        Icon::Footer => "footer",
        Icon::PageNumber => "page_number",
        Icon::PageCount => "page_count",
        Icon::Calendar => "calendar",
        Icon::Clock => "clock",
        Icon::FileName => "file_name",
        Icon::Back => "back",
        Icon::NewFile => "new",
        Icon::OpenFolder => "open",
        Icon::Info => "info",
        Icon::Print => "print",
        Icon::QuickAnalysis => "quick_analysis",
        Icon::Macro => "macros",
        Icon::Record => "record",
        Icon::Relative => "relative",
        Icon::Collapse => "collapse_dialog",
        Icon::Expand => "expand_dialog",
        Icon::Play => "replay_play",
        Icon::Step => "step",
        Icon::Continue => "continue",
        Icon::RunTo => "run_to",
        Icon::StopSquare => "square",
        Icon::Grow => "grow",
        Icon::Shrink => "shrink",
        Icon::Lasso => "lasso",
        Icon::InkToShape => "ink_to_shape",
        Icon::Ink(_) => "pencil",
        Icon::Highlighter => "highlighter_pen",
        Icon::Accessibility => "accessibility",
        Icon::Unlock => "unlock",
        Icon::History => "history",
        Icon::Sparkle => "sparkle",
        Icon::EditMacro => "edit",
        Icon::InsertAbove => "insert_above",
        Icon::InsertLeft => "insert_left",
        Icon::RowHeight => "row_height",
        Icon::Autofit => "autofit",
        Icon::Replace => "replace",
        Icon::ClearFormat => "clear_format",
        Icon::EyeOff => "eye_off",
        Icon::Eye => "eye",
        Icon::LightMode => "light_mode",
        Icon::Highlight => "highlight",
        Icon::Rules => "rules",
        Icon::HighlightFields => "highlight_fields",
        Icon::Envelope => "envelope",
        Icon::MarginsNormal => "margins_normal",
        Icon::MarginsWide => "margins_wide",
        Icon::MarginsNarrow => "margins_narrow",
        Icon::MarginsCustom => "margins_custom",
        Icon::PagePortrait => "page_portrait",
        Icon::PageLandscape => "page_landscape",
        Icon::CircleInvalid => "circle_invalid",
        Icon::ClearValidation => "clear_validation",
        Icon::PlaceInCell => "place_in_cell",
        Icon::PlaceOverCells => "place_over_cells",
        Icon::Export => "export",
        Icon::ExportCsv => "export_csv",
        Icon::ExportHtml => "export_html",
        Icon::PasteValues => "paste_values",
        Icon::PasteFormulas => "paste_formulas",
        Icon::PasteFormatting => "paste_formatting",
        Icon::PasteTranspose => "paste_transpose",
        Icon::PasteLink => "paste_link",
        Icon::PasteSpecial => "paste_special",
        Icon::FromClipboard => "from_clipboard",
        Icon::InsertSheet => "insert_sheet",
        Icon::DeleteRows => "delete_rows",
        Icon::DeleteColumns => "delete_columns",
        Icon::DeleteSheet => "delete_sheet",
        Icon::AutofitRowHeight => "autofit_row_height",
        Icon::AutofitColumnWidth => "autofit_column_width",
        Icon::ColumnWidth => "column_width",
        Icon::DefaultWidth => "default_width",
        Icon::RenameSheet => "rename_sheet",
        Icon::MoveCopySheet => "move_copy_sheet",
        Icon::CustomSort => "custom_sort",
        Icon::ReapplyFilter => "reapply_filter",
        Icon::ClearFilter => "clear_filter",
        Icon::ClearAll => "clear_all",
        Icon::ClearContents => "clear_contents",
        Icon::ClearComments => "clear_comments",
        Icon::ClearHyperlinks => "clear_hyperlinks",
        Icon::FillRight => "fill_right",
        Icon::FillLeft => "fill_left",
        Icon::FillUp => "fill_up",
        Icon::FillSeries => "fill_series",
        Icon::FlashFill => "flash_fill",
        Icon::MergeAcross => "merge_across",
        Icon::UnmergeCells => "unmerge_cells",
        Icon::FreezeTopRow => "freeze_top_row",
        Icon::FreezeFirstColumn => "freeze_first_column",
        Icon::UnfreezePanes => "unfreeze_panes",
        Icon::ClearPrintArea => "clear_print_area",
        Icon::RemovePageBreak => "remove_page_break",
        Icon::ResetPageBreaks => "reset_page_breaks",
        Icon::ShowHideNote => "show_hide_note",
        Icon::ConvertToComments => "convert_to_comments",
        Icon::CfHighlightCells => "cf_highlight_cells",
        Icon::CfTopBottom => "cf_top_bottom",
        Icon::CfDataBars => "cf_data_bars",
        Icon::CfColorScales => "cf_color_scales",
        Icon::CfIconSets => "cf_icon_sets",
        Icon::CfNewRule => "cf_new_rule",
        Icon::CfClearRules => "cf_clear_rules",
        Icon::CfManageRules => "cf_manage_rules",
        Icon::CfGreaterThan => "cf_greater_than",
        Icon::CfLessThan => "cf_less_than",
        Icon::CfBetween => "cf_between",
        Icon::CfEqualTo => "cf_equal_to",
        Icon::CfTextContains => "cf_text_contains",
        Icon::CfDateOccurring => "cf_date_occurring",
        Icon::CfDuplicateValues => "cf_duplicate_values",
        Icon::CfTop10Items => "cf_top10_items",
        Icon::CfTop10Percent => "cf_top10_percent",
        Icon::CfBottom10Items => "cf_bottom10_items",
        Icon::CfBottom10Percent => "cf_bottom10_percent",
        Icon::CfAboveAverage => "cf_above_average",
        Icon::CfBelowAverage => "cf_below_average",
        Icon::AngleCounterclockwise => "angle_counterclockwise",
        Icon::AngleClockwise => "angle_clockwise",
        Icon::RotateTextUp => "rotate_text_up",
        Icon::RotateTextDown => "rotate_text_down",
        Icon::HorizontalText => "horizontal_text",
        Icon::TextStacked => "text_stacked",
        Icon::GoTo => "go_to",
        Icon::GoToSpecial => "go_to_special",
        Icon::SelectConstants => "select_constants",
        Icon::GoalSeek => "goal_seek",
        Icon::ScenarioManager => "scenario_manager",
        Icon::DataTableWhatif => "data_table_whatif",
        Icon::FromTextCsv => "from_text_csv",
    }
}

/// Align Left and Align Right name a side of the cell, not the reading start, and the left and right
/// chevrons point where their caller places them (scroll arrows, submenu arrows), so they keep their
/// drawing in Arabic; every other directional icon mirrors with the interface.
fn follows_reading_direction(icon: Icon) -> bool {
    !matches!(icon, Icon::AlignLeft | Icon::AlignRight | Icon::Left | Icon::Right)
}

/// How a picture is painted: in the set's colours, or as a one-colour shape (icons inside the
/// sheet, which take the cell's or the shape's colour).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Look {
    Colour,
    Mask,
    /// White, with the drawing's detail kept as shades of white: for a coloured ground such as
    /// the green File pages, where the coloured drawings would lose contrast.
    White,
}

/// The pictures made so far: (id, pixels, dark, mirrored, look) -> texture.
type Made = HashMap<(&'static str, u32, bool, bool, Look), TextureHandle>;

/// The set's SVG for `id` at `size` points, rasterised to `px` pixels square.
fn raster(id: &str, size: u16, px: u32, dark: bool, mirrored: bool, look: Look) -> Option<ColorImage> {
    let theme = if dark { waraq_icons::Theme::Dark } else { waraq_icons::Theme::Light };
    let text = waraq_icons::svg(id, size, theme, mirrored)?;
    let tree = resvg::usvg::Tree::from_str(&text, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(px, px)?;
    let scale = px as f32 / tree.size().width().max(1.0);
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    let mut image = ColorImage::from_rgba_premultiplied([px as usize, px as usize], pixmap.data());
    match look {
        Look::Mask => {
            for p in &mut image.pixels {
                *p = Color32::from_white_alpha(p.a());
            }
        }
        Look::White => {
            for p in &mut image.pixels {
                let a = f32::from(p.a());
                if a > 0.0 {
                    let lum = (0.299 * f32::from(p.r()) + 0.587 * f32::from(p.g()) + 0.114 * f32::from(p.b())) / a;
                    *p = Color32::from_white_alpha((a * (0.35 + 0.65 * lum.clamp(0.0, 1.0))).round() as u8);
                }
            }
        }
        Look::Colour => {}
    }
    Some(image)
}

/// The texture for `id` at the rectangle's size, made once and kept in the context.
fn texture(ctx: &Context, id: &'static str, side: f32, dark: bool, mirrored: bool, look: Look) -> Option<TextureHandle> {
    let size = side.round().clamp(1.0, 256.0) as u16;
    let px = (f32::from(size) * ctx.pixels_per_point()).round().max(1.0) as u32;
    let key = (id, px, dark, mirrored, look);
    let store = egui::Id::new("waraq-shared-icons");
    if let Some(t) = ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).get(&key).cloned()) {
        return Some(t);
    }
    let image = raster(id, size, px, dark, mirrored, look)?;
    let handle = ctx.load_texture(format!("icon-{id}-{px}-{dark}-{mirrored}-{look:?}"), image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).insert(key, handle.clone()));
    Some(handle)
}

/// Whether an icon painted in colour `c` stands on a dark ground (the dark theme, or the green
/// File pages): the set's dark drawings are made for that.
fn on_dark(c: Color32) -> bool {
    let [r, g, b, _] = c.to_array();
    (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b)) > 150.0
}

fn paint_shared(p: &Painter, rect: Rect, icon: Icon, c: Color32, look: Look) {
    let ctx = p.ctx();
    let side = rect.width().min(rect.height());
    let square = Rect::from_center_size(rect.center(), vec2(side, side));
    let mirrored = follows_reading_direction(icon) && crate::rtl::on(ctx);
    let t = Tokens::get(ctx);
    let (dark, tint) = match look {
        Look::Mask => (false, c),
        Look::White => (true, Color32::WHITE),
        // A pen shows its ink colour; black ink would vanish on the dark ribbon.
        Look::Colour if matches!(icon, Icon::Ink(_)) => {
            let Icon::Ink(ink) = icon else { unreachable!() };
            let ink = if t.dark && ink.r().max(ink.g()).max(ink.b()) < 60 { t.text } else { ink };
            (false, if c == t.text_disabled { ink.gamma_multiply(0.4) } else { ink })
        }
        // A disabled command passes the disabled text colour; a coloured picture shows it by fading.
        Look::Colour if c == t.text_disabled => (t.dark, Color32::from_white_alpha(102)),
        Look::Colour => (on_dark(c), Color32::WHITE),
    };
    let look = if matches!(icon, Icon::Ink(_)) && look == Look::Colour { Look::Mask } else { look };
    if let Some(texture) = texture(ctx, shared_id(icon), side, dark, mirrored, look) {
        p.image(texture.id(), square, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
    }
}

/// `icon` from the shared set as an image for egui's own widgets (a menu's submenu buttons), drawn
/// for the current theme; `None` only if the set cannot draw it.
pub fn image(ctx: &Context, icon: Icon, side: f32) -> Option<egui::Image<'static>> {
    let mirrored = follows_reading_direction(icon) && crate::rtl::on(ctx);
    let dark = Tokens::get(ctx).dark;
    let texture = texture(ctx, shared_id(icon), side, dark, mirrored, Look::Colour)?;
    Some(egui::Image::from_texture(egui::load::SizedTexture::new(texture.id(), vec2(side, side))))
}

/// Draws `icon` into `rect` (square-ish) from the shared set. `c` is the colour the place would
/// give a one-colour icon: it picks the light or dark drawing, and the disabled colour fades it.
pub fn paint(p: &Painter, rect: Rect, icon: Icon, c: Color32) {
    paint_shared(p, rect, icon, c, Look::Colour);
}

/// Draws `icon` like [`paint`]; the set's icons carry their own colours, so the accent a button
/// asks for is already in the drawing.
pub fn paint_accent(p: &Painter, rect: Rect, icon: Icon, c: Color32, _accent: Option<Color32>) {
    paint_shared(p, rect, icon, c, Look::Colour);
}

/// Draws `icon` in white on a coloured ground (the green File pages' side bar).
pub fn paint_on_accent(p: &Painter, rect: Rect, icon: Icon) {
    paint_shared(p, rect, icon, Color32::WHITE, Look::White);
}

/// Draws `icon` on the sheet as a one-colour shape in `c` (a check box's tick, a filter button,
/// an inserted icon in its fill colour).
pub fn paint_on_sheet(p: &Painter, rect: Rect, icon: Icon, c: Color32) {
    paint_shared(p, rect, icon, c, Look::Mask);
}

/// The code-drawn icon that stands in for a character the current fonts cannot draw (`✕` and
/// `✓` have no bundled egui face). Interface chrome uses this instead of painting a tofu box; a
/// workbook cell still needs a real glyph because its characters are user data.
pub fn fallback_for_symbol(c: char) -> Option<Icon> {
    match c {
        '✕' => Some(Icon::Close),
        '✓' => Some(Icon::Check),
        _ => None,
    }
}

/// Icons offered by Insert › Icons, by name.
pub const LIBRARY: &[(&str, Icon)] = &[
    ("check", Icon::Check),
    ("close", Icon::Close),
    ("plus", Icon::Plus),
    ("minus", Icon::Minus),
    ("chart", Icon::Chart),
    ("line chart", Icon::ChartLine),
    ("pie chart", Icon::ChartPie),
    ("scatter", Icon::ChartScatter),
    ("table", Icon::Table),
    ("sum", Icon::Sum),
    ("filter", Icon::Filter),
    ("lock", Icon::Lock),
    ("comment", Icon::Comment),
    ("note", Icon::Note),
    ("picture", Icon::Picture),
    ("book", Icon::Book),
    ("folder", Icon::Folder),
    ("search", Icon::Search),
    ("calculator", Icon::Calc),
    ("link", Icon::Link),
    ("pen", Icon::Pen),
    ("share", Icon::Share),
    ("settings", Icon::Settings),
    ("home", Icon::Home),
    ("save", Icon::Save),
    ("theme", Icon::Theme),
    ("shapes", Icon::Shapes),
    ("text", Icon::TextBox),
    ("trace", Icon::Trace),
    ("validation", Icon::Validation),
];

pub fn from_name(name: &str) -> Option<Icon> {
    LIBRARY.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, i)| *i)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each id `shared_id` names exists in the set and draws something in both themes.
    #[test]
    fn every_shared_id_is_in_the_set_and_draws() {
        let src = include_str!("icons.rs");
        let body = &src[src.find("pub fn shared_id").unwrap()..src.find("fn follows_reading_direction").unwrap()];
        let ids: Vec<&str> = body.split("=> \"").skip(1).map(|rest| rest.split('"').next().unwrap()).collect();
        assert!(ids.len() > 140, "{} ids read", ids.len());
        for id in ids {
            assert!(waraq_icons::info(id).is_some(), "{id} is not in waraq-icons");
            let light = raster(id, 16, 16, false, false, Look::Colour).expect("light");
            assert!(light.pixels.iter().any(|p| p.a() > 0), "{id} is empty");
            assert!(raster(id, 32, 32, true, false, Look::Colour).is_some(), "{id} dark 32");
        }
        for (_, icon) in LIBRARY {
            assert!(waraq_icons::info(shared_id(*icon)).is_some());
        }
    }

    /// The source names no icon outside the set: the legacy count is zero.
    #[test]
    fn no_icon_is_drawn_by_the_app() {
        let src = include_str!("icons.rs");
        let body = &src[src.find("pub fn shared_id").unwrap()..src.find("fn follows_reading_direction").unwrap()];
        let variants = src[src.find("pub enum Icon {").unwrap()..].split('}').next().unwrap();
        let mut legacy = Vec::new();
        for line in variants.lines().map(str::trim).filter(|l| !l.starts_with("//") && !l.is_empty() && *l != "pub enum Icon {") {
            let name = line.trim_end_matches(',').split('(').next().unwrap();
            if !body.contains(&format!("Icon::{name}")) {
                legacy.push(name.to_string());
            }
        }
        assert!(legacy.is_empty(), "icons without a shared drawing: {legacy:?}");
        assert!(!src.contains(concat!("g.", "line(")), "an icon is still drawn in code");
    }

    #[test]
    fn mask_keeps_the_shape_in_one_colour() {
        let m = raster("check", 16, 16, false, false, Look::Mask).unwrap();
        assert!(m.pixels.iter().all(|p| p.r() == p.a() && p.g() == p.a() && p.b() == p.a()));
    }
}
