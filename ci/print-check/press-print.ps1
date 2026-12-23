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

function Find-All([string[]] $Names) {
    $root = $AE::FromHandle($script:hwnd)
    $found = @()
    foreach ($n in $Names) {
        $cond = New-Object System.Windows.Automation.PropertyCondition($AE::NameProperty, $n)
        $found += @($root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond))
    }
    $found | Where-Object { -not $_.Current.BoundingRectangle.IsEmpty -and $_.Current.BoundingRectangle.Width -gt 0 }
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
    Write-Output "printed: $Keep ($((Get-Item $Keep).Length) bytes)"
}

if (-not $Printer -or -not $PrintFile) { throw 'run setup-file-printer.ps1 first (WARAQ_CI_PRINTER, WARAQ_CI_PRINT_FILE)' }
# The exe prints to the printer its Print page picks: the default one.
Get-CimInstance Win32_Printer -Filter "Name='$Printer'" | Invoke-CimMethod -MethodName SetDefaultPrinter | Out-Null
Remove-Item $PrintFile -Force -ErrorAction SilentlyContinue
$script:lastLen = -1

$proc = Start-Process -FilePath $Exe -ArgumentList "`"$Workbook`"" -PassThru
$script:hwnd = Wait-Until { $proc.Refresh(); if ($proc.HasExited) { throw "the exe exited ($($proc.ExitCode))" }; if ($proc.MainWindowHandle -ne 0) { $proc.MainWindowHandle } } 90 'the exe window'
[WaraqNative]::ShowWindow($script:hwnd, 9) | Out-Null
[WaraqNative]::MoveWindow($script:hwnd, 0, 0, 1400, 820, $true) | Out-Null
Start-Sleep -Seconds 6
Save-Picture 'exe-01-start'

try {
    # The licence card on a computer with no account: open read-only.
    $ro = $null
    try { $ro = Find-One @('افتح للقراءة فقط', 'Open read-only') 20 } catch { Write-Output 'no licence card' }
    if ($ro) { Save-Picture 'exe-02-licence-card'; Click $ro }
    # The Arabic interface.
    try { Click (Find-One @('العربية') 10) } catch { Write-Output 'no language button' }
    Start-Sleep -Seconds 2
    Save-Picture 'exe-03-workbook-ar'
    # Narrow windows, then back.
    foreach ($w in 1000, 760) {
        [WaraqNative]::MoveWindow($script:hwnd, 0, 0, $w, 820, $true) | Out-Null
        Start-Sleep -Seconds 2
        Save-Picture "exe-narrow-$w"
    }
    [WaraqNative]::MoveWindow($script:hwnd, 0, 0, 1400, 820, $true) | Out-Null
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
    [WaraqNative]::SetCursorPos($r.Left + 700, $r.Top + 420) | Out-Null
    [WaraqNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); [WaraqNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
    $hkl = [WaraqNative]::LoadKeyboardLayout('00000401', 1)
    [WaraqNative]::PostMessage($script:hwnd, 0x0050, [IntPtr]::Zero, $hkl) | Out-Null   # WM_INPUTLANGCHANGEREQUEST
    Start-Sleep -Seconds 2
    $thread = [WaraqNative]::GetWindowThreadProcessId($script:hwnd, [IntPtr]::Zero)
    $layout = ([WaraqNative]::GetKeyboardLayout($thread).ToInt64() -band 0xFFFF)
    Write-Output ("keyboard layout of the window: 0x{0:X4}" -f $layout)
    if ($layout -ne 0x0401) { throw ("the window's keyboard is 0x{0:X4}, not Arabic (0x0401)" -f $layout) }
    Press-Scan 0x1D; Press-Scan 0x19; Start-Sleep -Milliseconds 80; Press-Scan 0x19 -Up; Press-Scan 0x1D -Up   # Ctrl+P
    Start-Sleep -Seconds 3
    Save-Picture 'exe-ctrlp-arabic-keyboard'
    Click (Find-One @('طباعة', 'Print') 20 -Largest)
    Wait-Printed (Join-Path $Pictures 'printed-exe-ctrlp.pdf')
    Save-Picture 'exe-after-second-print'
} catch {
    Save-Picture 'exe-failed'
    throw
} finally {
    if (-not $proc.HasExited) { $proc.Kill() }
}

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
