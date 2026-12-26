# Waraq release print check, the exe part (Windows PowerShell 5.1: it needs UI Automation).
#
# Drives the SHIPPED exe the way a person does, with no switch in the exe:
#   1. starts it with a workbook, sizes the window, switches the interface to Arabic;
#   2. if the licence card asks, opens read-only (printing is allowed there);
#   3. File > Print > presses the Print button  -> printed-exe-button.pdf;
#   4. closes File, switches the keyboard to Arabic (101), presses Ctrl+P as the PHYSICAL keys
#      (scan codes, so the layout turns P into its Arabic letter), presses Print again in the same
#      session                                    -> printed-exe-ctrlp.pdf;
#   5. adds both to the manifest with the job the engine sent for the same sheet as their source,
#      so check-pdf.py compares them page by page;
#   6. saves a picture of every page it passes (and of narrow windows) for the design gate.
#
# The printer is setup-file-printer.ps1's file printer, made the default first. Names come from the
# accessibility tree (AccessKit -> UI Automation), in either language.
param(
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Workbook,
    [Parameter(Mandatory)] [string] $Manifest,
    [Parameter(Mandatory)] [string] $Pictures,
    # The manifest entry whose job (source) the exe's prints are compared with.
    [string] $SourceLabel = 'print: right-to-left sheet, A4 portrait',
    [string] $Printer = $env:WARAQ_CI_PRINTER,
    [string] $PrintFile = $env:WARAQ_CI_PRINT_FILE
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WaraqNative {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hh, bool repaint);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayout(string id, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, IntPtr pid);
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint action, uint param, ref IntPtr value, uint flags);
}
"@
[WaraqNative]::SetProcessDPIAware() | Out-Null
$AE = [System.Windows.Automation.AutomationElement]
New-Item -ItemType Directory -Force $Pictures | Out-Null

function Wait-Until([scriptblock] $Test, [int] $Seconds, [string] $What) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $r = & $Test
        if ($r) { return $r }
        Start-Sleep -Milliseconds 500
    }
    throw "timed out after $Seconds s waiting for $What"
}

function Save-Picture([string] $Name) {
    $r = New-Object WaraqNative+RECT
    [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    $w = $r.Right - $r.Left; $h = $r.Bottom - $r.Top
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($r.Left, $r.Top, 0, 0, $bmp.Size)
    $bmp.Save((Join-Path $Pictures "$Name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    Write-Output "picture: $Name.png"
}

# A name as a person reads it: no Arabic diacritics (تابِع = تابع), no access-key marks, trimmed.
function Plain([string] $Name) {
    if (-not $Name) { return '' }
    ($Name -replace '[\u064B-\u0652\u0670&]', '').Trim()
}

# Every element of the window with a name and a place on screen (AccessKit builds its tree on the
# first UI Automation query, so an empty answer is retried by the callers).
function All-Named {
    # The app draws only when something happens, and AccessKit sends its tree on the next frame
    # after the first query: a pointer move over the window gives it that frame.
    $r = New-Object WaraqNative+RECT
    [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    $script:jiggle = -$script:jiggle
    [WaraqNative]::SetCursorPos([int](($r.Left + $r.Right) / 2) + $script:jiggle, $r.Bottom - 60) | Out-Null
    Start-Sleep -Milliseconds 150
    $root = $AE::FromHandle($script:hwnd)
    @($root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) |
        Where-Object { $_.Current.Name -and -not $_.Current.BoundingRectangle.IsEmpty -and $_.Current.BoundingRectangle.Width -gt 0 }
}

# The elements named one of $Names: the same name first, else a name that holds it.
function Find-All([string[]] $Names) {
    $all = @(All-Named)
    $script:lastSeen = $all
    $want = $Names | ForEach-Object { Plain $_ }
    $same = @($all | Where-Object { $want -contains (Plain $_.Current.Name) })
    if ($same.Count) { return $same }
    @($all | Where-Object { $n = Plain $_.Current.Name; @($want | Where-Object { $n.Contains($_) }).Count -gt 0 })
}

# What UI Automation saw last, for the gate when a search fails.
function Save-Seen {
    # The window as UI Automation sees it, and its raw children, for when nothing is named.
    try {
        $root = $AE::FromHandle($script:hwnd)
        $c = $root.Current
        $walker = [System.Windows.Automation.TreeWalker]::RawViewWalker
        $kids = @(); $k = $walker.GetFirstChild($root)
        while ($k -and $kids.Count -lt 40) { $kids += ("  child: {0} '{1}' class '{2}' framework '{3}'" -f $k.Current.ControlType.ProgrammaticName, $k.Current.Name, $k.Current.ClassName, $k.Current.FrameworkId); $k = $walker.GetNextSibling($k) }
        $script:rootInfo = @(("root: {0} '{1}' class '{2}' framework '{3}' pid {4}" -f $c.ControlType.ProgrammaticName, $c.Name, $c.ClassName, $c.FrameworkId, $c.ProcessId)) + $kids
    } catch { $script:rootInfo = @("root: $_") }
    $lines = @($script:lastSeen | ForEach-Object { $b = $_.Current.BoundingRectangle; "{0}`t{1}`t{2:0},{3:0} {4:0}x{5:0}" -f $_.Current.ControlType.ProgrammaticName, $_.Current.Name, $b.X, $b.Y, $b.Width, $b.Height })
    [System.IO.File]::WriteAllLines((Join-Path $Pictures 'exe-uia-names.txt'), [string[]] (@("$($lines.Count) named elements") + $script:rootInfo + $lines), (New-Object System.Text.UTF8Encoding $false))
}

# The element named one of $Names; with -Largest the biggest of them (the Print page's big button,
# not the File menu's Print entry of the same name).
function Find-One([string[]] $Names, [int] $Seconds = 30, [switch] $Largest) {
    Wait-Until {
        $all = @(Find-All $Names)
        if ($all.Count -eq 0) { return $null }
        if ($Largest) { $all | Sort-Object { $_.Current.BoundingRectangle.Width * $_.Current.BoundingRectangle.Height } -Descending | Select-Object -First 1 }
        else { $all[0] }
    } $Seconds ($Names -join ' / ')
}

function Click([System.Windows.Automation.AutomationElement] $El) {
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    $b = $El.Current.BoundingRectangle
    [WaraqNative]::SetCursorPos([int]($b.X + $b.Width / 2), [int]($b.Y + $b.Height / 2)) | Out-Null
    Start-Sleep -Milliseconds 150
    [WaraqNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)   # left down
    Start-Sleep -Milliseconds 60
    [WaraqNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)   # left up
    Start-Sleep -Milliseconds 900
}

# A key by its scan code (the physical key): the active layout decides the character it types.
function Press-Scan([byte] $Scan, [switch] $Up) {
    $flags = 0x0008; if ($Up) { $flags = $flags -bor 0x0002 }
    [WaraqNative]::keybd_event(0, $Scan, $flags, [UIntPtr]::Zero)
}

function Wait-Printed([string] $Keep) {
    $last = -1
    $file = Wait-Until {
        if (-not (Test-Path $PrintFile)) { return $null }
        $len = (Get-Item $PrintFile).Length
        if ($len -gt 0 -and $len -eq $script:lastLen) {
            $bytes = [System.IO.File]::ReadAllBytes($PrintFile)
            $tail = [System.Text.Encoding]::ASCII.GetString($bytes, [Math]::Max(0, $bytes.Length - 32), [Math]::Min(32, $bytes.Length))
            if ($tail.TrimEnd() -match '%%EOF$') { return $PrintFile }
        }
        $script:lastLen = $len
        $null
    } 180 "the file printer's PDF"
    Copy-Item $file $Keep -Force
    Remove-Item $PrintFile -Force
    $script:lastLen = -1
    Write-Output "printed: $Keep ($((Get-Item $Keep).Length) bytes) at $((Get-Date).ToUniversalTime().ToString('HH:mm:ss')) UTC"
}

# How many P key presses the program's own log has seen (egui-winit's trace): tells whether a
# keystroke reached the program at all.
function Keys-Seen {
    $f = Join-Path $env:APPDATA 'SheetsWaraq\logs\sheetswaraq.log'
    if (-not (Test-Path $f)) { return -1 }
    @(Get-Content $f -Encoding UTF8 | Select-String -SimpleMatch 'physical Code(KeyP)').Count
}

# Whether File is open (Ctrl+P opens it on its Print page): its Back entry is there.
# The accessibility tree can lag a frame behind, so the keys must also be in the program's log.
function Print-Page-Open([int] $KeysBefore) {
    (Keys-Seen) -gt $KeysBefore -and @(Find-All @('رجوع', 'Back')).Count -gt 0
}

# Escape to the sheet and a click in it, so the grid has the keyboard.
function Back-To-Sheet {
    [WaraqNative]::keybd_event(0x1B, 0, 0, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x1B, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
    $r = New-Object WaraqNative+RECT; [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    [WaraqNative]::SetCursorPos($r.Left + [int](($r.Right - $r.Left) / 2), $r.Top + [int](($r.Bottom - $r.Top) / 2)) | Out-Null
    [WaraqNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); [WaraqNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
}

# Ctrl+P as a keyboard sends it (scan codes, the layout picks the character), then as virtual keys
# if that did nothing. Returns how it opened Print ('scan codes' / 'virtual keys'), or $null.
function Try-CtrlP([string] $Tag) {
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    $fg = [WaraqNative]::GetForegroundWindow()
    Write-Output ("{0} keyboard: the foreground window is {1}" -f $Tag, $(if ($fg -eq $script:hwnd) { 'the program' } else { "another window (0x{0:X})" -f $fg.ToInt64() }))
    $before = Keys-Seen
    Press-Scan 0x1D; Press-Scan 0x19; Start-Sleep -Milliseconds 80; Press-Scan 0x19 -Up; Press-Scan 0x1D -Up
    Start-Sleep -Seconds 3
    Save-Picture "exe-ctrlp-$Tag-keyboard" | Out-Host
    if (Print-Page-Open $before) { return 'scan codes' }
    [WaraqNative]::keybd_event(0x11, 0x1D, 0, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x50, 0x19, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 80
    [WaraqNative]::keybd_event(0x50, 0x19, 2, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x11, 0x1D, 2, [UIntPtr]::Zero)
    Start-Sleep -Seconds 3
    Save-Picture "exe-ctrlp-$Tag-keyboard-vk" | Out-Host
    if (Print-Page-Open $before) { return 'virtual keys' }
    $null
}

if (-not $Printer -or -not $PrintFile) { throw 'run setup-file-printer.ps1 first (WARAQ_CI_PRINTER, WARAQ_CI_PRINT_FILE)' }
# The exe prints to the printer its Print page picks: the default one.
Get-CimInstance Win32_Printer -Filter "Name='$Printer'" | Invoke-CimMethod -MethodName SetDefaultPrinter | Out-Null
Remove-Item $PrintFile -Force -ErrorAction SilentlyContinue
$script:lastLen = -1
$script:lastSeen = @()
$script:jiggle = 7
$script:rootInfo = @()

# The program's own log, with egui-winit's line for every key (logical and physical): what a
# keystroke became inside the program, for when a shortcut does nothing.
$env:RUST_LOG = 'info,egui_winit=trace'
# The Arabic keyboard from the program's first moment, as an Arabic user has it: the default input
# language for new threads. Switching a running window's layout (WM_INPUTLANGCHANGEREQUEST) left
# the runner delivering no key to the program at all, which tested the runner, not the program.
$hklArabic = [WaraqNative]::LoadKeyboardLayout('00000401', 1)
# The user's language list with Arabic first and its keyboard as the default input method, as an
# Arabic Windows has it, then the system default for new threads.
$langs = New-WinUserLanguageList ar-SA
$langs.Add('en-US')
Set-WinUserLanguageList $langs -Force -WarningAction SilentlyContinue
Set-WinDefaultInputMethodOverride -InputTip '0401:00000401'
if (-not [WaraqNative]::SystemParametersInfo(0x005A, 0, [ref] $hklArabic, 2)) { Write-Output 'SPI_SETDEFAULTINPUTLANG refused' }
# Read-only proof: the workbook the program opens, views, prints and exports stays byte for byte the same.
$hashBefore = (Get-FileHash $Workbook -Algorithm SHA256).Hash
$proc = Start-Process -FilePath $Exe -ArgumentList "`"$Workbook`"" -PassThru
# The program's visible top-level window. Not MainWindowHandle: that can be winit's hidden
# «Winit Thread Event Target» window, which has no accessibility tree.
function App-Window {
    $proc.Refresh()
    if ($proc.HasExited) { throw "the exe exited ($($proc.ExitCode))" }
    $cond = New-Object System.Windows.Automation.PropertyCondition($AE::ProcessIdProperty, $proc.Id)
    $wins = @([System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) |
        Where-Object { $_.Current.ClassName -ne 'Winit Thread Event Target' -and $_.Current.Name -and -not $_.Current.BoundingRectangle.IsEmpty } |
        Sort-Object { $_.Current.BoundingRectangle.Width * $_.Current.BoundingRectangle.Height } -Descending
    if ($wins) { Write-Output ("window: '{0}' class '{1}'" -f $wins[0].Current.Name, $wins[0].Current.ClassName) | Out-Host; [IntPtr] $wins[0].Current.NativeWindowHandle }
}
$script:hwnd = Wait-Until { App-Window } 90 'the exe window'
[WaraqNative]::ShowWindow($script:hwnd, 9) | Out-Null
# The runner's screen is 1024 x 768: the window fills it, less the taskbar.
Add-Type -AssemblyName System.Windows.Forms
$area = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$W = [Math]::Min(1400, $area.Width); $H = [Math]::Min(820, $area.Height)
Write-Output "screen work area $($area.Width) x $($area.Height); window $W x $H"
[WaraqNative]::MoveWindow($script:hwnd, 0, 0, $W, $H, $true) | Out-Null
Start-Sleep -Seconds 6
Save-Picture 'exe-01-start'
# The accessibility tree comes up on the first query: wait for it, and keep what it shows.
try { $n = Wait-Until { $c = @(All-Named).Count; if ($c -gt 20) { $c } } 30 'the accessibility tree'; Write-Output "accessibility tree: $n named elements" } catch { Write-Output "accessibility tree: $_" }
$script:lastSeen = @(All-Named); Save-Seen

try {
    # The licence card on a computer with no account: open read-only.
    $ro = $null
    try { $ro = Find-One @('تابع للقراءة فقط', 'Continue read-only', 'افتح للقراءة فقط', 'Open read-only') 20 } catch { Write-Output 'no licence card' }
    if ($ro) { Save-Picture 'exe-02-licence-card'; Click $ro }
    # The Arabic interface.
    try { Click (Find-One @('العربية') 5) } catch { Write-Output 'no language button' }
    Start-Sleep -Seconds 2
    Save-Picture 'exe-03-workbook-ar'
    # Narrow windows, then back.
    foreach ($w in 900, 760) {
        [WaraqNative]::MoveWindow($script:hwnd, 0, 0, $w, $H, $true) | Out-Null
        Start-Sleep -Seconds 2
        Save-Picture "exe-narrow-$w"
    }
    [WaraqNative]::MoveWindow($script:hwnd, 0, 0, $W, $H, $true) | Out-Null
    Start-Sleep -Seconds 2

    # 1. File > Print > Print.
    Click (Find-One @('ملف', 'File'))
    Save-Picture 'exe-file-home'
    foreach ($page in @(@('معلومات', 'Info', 'info'), @('فتح', 'Open', 'open'), @('تصدير', 'Export', 'export'))) {
        try { Click (Find-One $page[0..1] 10); Start-Sleep -Seconds 1; Save-Picture "exe-file-$($page[2])" } catch { Write-Output "no $($page[2]) page: $_" }
    }
    Click (Find-One @('طباعة', 'Print'))
    Start-Sleep -Seconds 3
    Save-Picture 'exe-file-print'
    Click (Find-One @('طباعة', 'Print') -Largest)
    Wait-Printed (Join-Path $Pictures 'printed-exe-button.pdf')
    Save-Picture 'exe-after-button-print'

    # 2. Back to the sheet, Arabic keyboard, Ctrl+P by the physical keys, Print again.
    [WaraqNative]::keybd_event(0x1B, 0, 0, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x1B, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
    $r = New-Object WaraqNative+RECT; [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    [WaraqNative]::SetCursorPos($r.Left + [int]($W / 2), $r.Top + [int]($H / 2)) | Out-Null
    [WaraqNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); [WaraqNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
    $thread = [WaraqNative]::GetWindowThreadProcessId($script:hwnd, [IntPtr]::Zero)
    $layout = ([WaraqNative]::GetKeyboardLayout($thread).ToInt64() -band 0xFFFF)
    Write-Output ("keyboard layout of the window at start: 0x{0:X4}" -f $layout)
    # Not Arabic yet: switch the way a user does, Left Alt+Shift (the Windows language hotkey).
    for ($try = 0; $try -lt 3 -and $layout -ne 0x0401; $try++) {
        [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
        [WaraqNative]::keybd_event(0xA4, 0x38, 0, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0xA0, 0x2A, 0, [UIntPtr]::Zero)
        Start-Sleep -Milliseconds 100
        [WaraqNative]::keybd_event(0xA0, 0x2A, 2, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0xA4, 0x38, 2, [UIntPtr]::Zero)
        Start-Sleep -Seconds 1
        $layout = ([WaraqNative]::GetKeyboardLayout($thread).ToInt64() -band 0xFFFF)
        Write-Output ("keyboard layout after Alt+Shift: 0x{0:X4}" -f $layout)
    }
    Back-To-Sheet
    if ($layout -ne 0x0401) { throw ("the window's keyboard is 0x{0:X4}, not Arabic (0x0401): the fault is in the script" -f $layout) }
    $keysBefore = Keys-Seen
    $arabic = Try-CtrlP 'arabic'
    if (-not $arabic) {
        $keysAfter = Keys-Seen
        Write-Output "P presses in the program's log: $keysBefore before the Arabic try, $keysAfter after"
        $verdict = if ($keysAfter -le $keysBefore) { 'the script: no key press reached the program' }
            else { 'the program: the P key reached it on the Arabic keyboard and Print did not open' }
        throw "Ctrl+P on the Arabic keyboard did not open Print; the fault is in $verdict"
    }
    Write-Output "Ctrl+P on the Arabic keyboard ($arabic) opened Print"
    Click (Find-One @('طباعة', 'Print') 20 -Largest)
    Wait-Printed (Join-Path $Pictures 'printed-exe-ctrlp.pdf')
    Save-Picture 'exe-after-second-print'

    # 3. File > Export through the system Save dialog (export works read-only too): Create PDF, then the CSV
    # and web page rows. Excel shows no message after an export; the File view closing is the sign.
    function Export-Through([string[]] $Row, [string] $Path, [string] $Picture) {
        Remove-Item $Path -Force -ErrorAction SilentlyContinue
        Back-To-Sheet
        Click (Find-One @('ملف', 'File'))
        Click (Find-One @('تصدير', 'Export') 10)
        Start-Sleep -Seconds 1
        if ($Picture) { Save-Picture $Picture }
        Click (Find-One $Row 10)
        # The Save dialog is the system's own window of the program (class #32770).
        $dialog = Wait-Until {
            $cond = New-Object System.Windows.Automation.PropertyCondition($AE::ProcessIdProperty, $proc.Id)
            @($AE::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) | Where-Object { $_.Current.ClassName -eq '#32770' } | Select-Object -First 1
        } 30 'the Save dialog'
        $nameCond = New-Object System.Windows.Automation.PropertyCondition($AE::AutomationIdProperty, '1001')
        $nameBox = Wait-Until { $dialog.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $nameCond) } 15 'the file name box'
        # Typed as a person does (setting the box's value alone left the dialog's suggested name).
        $nameBox.SetFocus()
        Start-Sleep -Milliseconds 300
        $value = $nameBox.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        # Emptied first (Ctrl+A in this box types an «a» instead of selecting), then typed.
        $value.SetValue('')
        [System.Windows.Forms.SendKeys]::SendWait($Path)
        Start-Sleep -Milliseconds 400
        $typed = $value.Current.Value
        Write-Output ("save dialog: file name '{0}'" -f $typed)
        if ($typed -ne $Path) { throw "the Save dialog's file name is '$typed', not '$Path': the fault is in the script" }
        [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
        try {
            Wait-Until { if ((Test-Path $Path) -and (Get-Item $Path).Length -gt 200) { $true } } 60 "the exported $([IO.Path]::GetExtension($Path))" | Out-Null
        } catch {
            # Where it went instead, for the gate.
            Get-ChildItem -Path (Split-Path $Workbook), ([Environment]::GetFolderPath('MyDocuments')), $Pictures -ErrorAction SilentlyContinue |
                Where-Object { $_.LastWriteTime -gt (Get-Date).AddMinutes(-3) } | ForEach-Object { Write-Output "recent file: $($_.FullName) ($($_.Length) bytes)" }
            throw
        }
        Start-Sleep -Seconds 2
    }
    $exported = Join-Path $Pictures 'exported-exe.pdf'
    Export-Through @('إنشاء PDF', 'Create PDF') $exported 'exe-file-export-page'
    Save-Picture 'exe-after-export'
    Write-Output ("export: File > Export > Create PDF wrote {0} bytes" -f (Get-Item $exported).Length)
    $csv = Join-Path $Pictures 'exported-exe.csv'
    Export-Through @('CSV (محدد بفواصل)', 'CSV (Comma delimited)') $csv $null
    Save-Picture 'exe-after-export-csv'
    $html = Join-Path $Pictures 'exported-exe.html'
    Export-Through @(('صفحة ويب (' + [char]0x200E + '.html)'), 'صفحة ويب (.html)', 'Web Page (.html)') $html $null
    Save-Picture 'exe-after-export-html'
    # Both copies hold the sheet's Latin and Arabic cells, as UTF-8.
    foreach ($file in @($csv, $html)) {
        $text = [IO.File]::ReadAllText($file, [Text.Encoding]::UTF8)
        foreach ($want in @('Row 1', 'نص 1')) {
            if (-not $text.Contains($want)) { throw "export: $([IO.Path]::GetFileName($file)) lacks the cell text '$want'" }
        }
        Write-Output ("export: File > Export wrote {0} ({1} bytes) with the sheet's Latin and Arabic cells" -f [IO.Path]::GetFileName($file), (Get-Item $file).Length)
    }
} catch {
    Save-Picture 'exe-failed'
    Save-Seen
    throw
} finally {
    if (-not $proc.HasExited) { $proc.Kill() }
    Start-Sleep -Seconds 1
    $log = Get-ChildItem -Path $env:APPDATA, $env:LOCALAPPDATA -Recurse -Filter 'sheetswaraq.log' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($log) {
        Copy-Item $log.FullName (Join-Path $Pictures 'exe-sheetswaraq.log')
        Write-Output "program log: $($log.FullName)"
        Get-Content $log.FullName -Encoding UTF8 | Select-String -Pattern 'KeyP|ControlLeft' | Select-Object -Last 24 | ForEach-Object { "  $($_.Line)" }
    } else { Write-Output 'program log: not found' }
}

$hashAfter = (Get-FileHash $Workbook -Algorithm SHA256).Hash
if ($hashAfter -ne $hashBefore) { throw "read-only: the workbook changed ($hashBefore -> $hashAfter)" }
Write-Output "read-only: opened, viewed, printed twice and exported (PDF, CSV, web page); the workbook is unchanged (sha256 $hashBefore)"

# 3. Into the manifest, against the job the engine sent for the same sheet.
$m = Get-Content $Manifest -Raw -Encoding UTF8 | ConvertFrom-Json
$base = $m.entries | Where-Object { $_.label -eq $SourceLabel -and $_.source } | Select-Object -First 1
if (-not $base) { throw "no manifest entry '$SourceLabel' with a source" }
$entries = [System.Collections.ArrayList]@($m.entries)
foreach ($p in @(@('exe: File > Print > Print button', 'printed-exe-button.pdf'), @('exe: Ctrl+P on the Arabic keyboard, second print', 'printed-exe-ctrlp.pdf'))) {
    $e = $base.PSObject.Copy()
    $e.label = $p[0]
    $e.file = (Join-Path $Pictures $p[1])
    [void] $entries.Add($e)
}
$m.entries = $entries
[System.IO.File]::WriteAllText($Manifest, ($m | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding $false))
Write-Output 'press-print: both prints from the exe are in the manifest'
