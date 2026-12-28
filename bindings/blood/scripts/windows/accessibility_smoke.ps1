# Run in a logged-in Windows desktop session. Every query is scoped to the
# exact window owned by the gallery process created for the current case.
param([Parameter(Mandatory = $true)][string] $Binary)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
if (-not ('BloodHeroTests.GalleryWindow' -as [type])) {
    Add-Type -Namespace BloodHeroTests -Name GalleryWindow -MemberDefinition @'
        [System.Runtime.InteropServices.DllImport("user32.dll")]
        public static extern System.IntPtr GetForegroundWindow();
        [System.Runtime.InteropServices.DllImport("user32.dll")]
        public static extern bool SetForegroundWindow(System.IntPtr hwnd);
'@
}
$gallery = (Resolve-Path -LiteralPath $Binary).Path
$flags = [System.Windows.Automation.TreeScope]::Descendants

function Wait-GalleryState([string]$name, [scriptblock]$read) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.Elapsed.TotalSeconds -lt 6) {
        $test = & $read
        if ($test) { return $test }
        Start-Sleep -Milliseconds 80
    }
    throw "Timeout for $name"
}

function Get-GalleryElement([string]$title) {
    $condition = [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty, $title)
    return $window.FindFirst($flags, $condition)
}

function Find-GalleryElement([string]$title) {
    return Wait-GalleryState $title { Get-GalleryElement $title }
}

function Get-GalleryToggle($element) { return $element.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern) }

function Invoke-GalleryButton($element) { $element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }

function Get-GalleryValue($field) { return $field.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value }

function Test-GalleryScene([string]$scene, [scriptblock]$body) {
    $app = Start-Process -FilePath $gallery -ArgumentList @('--scene',$scene) -PassThru
    $failure = $null
    try {
        $hwnd = Wait-GalleryState 'visible window' {
            $app.Refresh()
            if ($app.HasExited) { throw "Early exit code $($app.ExitCode)" }
            if ($app.MainWindowHandle -ne [IntPtr]::Zero) { return $app.MainWindowHandle }
        }
        Start-Sleep -Milliseconds 700
        $window = [System.Windows.Automation.AutomationElement]::FromHandle($hwnd)
        if ($window.Current.ProcessId -ne $app.Id) { throw 'Wrong window' }
        # A newly launched editor can have logical focus before its window is
        # foreground. The native edit host checks both before accepting a value.
        if ([BloodHeroTests.GalleryWindow]::GetForegroundWindow() -ne $hwnd) {
            $null = [BloodHeroTests.GalleryWindow]::SetForegroundWindow($hwnd)
        }
        $null = Wait-GalleryState 'Foreground gallery' {
            [BloodHeroTests.GalleryWindow]::GetForegroundWindow() -eq $hwnd
        }
        & $body
    } catch {
        # A failed launch may have no window to close. Report the first
        # failed assertion even when the process also needs cleanup.
        $failure = $_
    } finally {
        if (-not $app.HasExited) { $null = $app.CloseMainWindow() }
        $closed = $app.WaitForExit(5500)
        if (-not $closed) {
            $app.Kill()
            $app.WaitForExit()
        }
        $code = $app.ExitCode
        $app.Dispose()
    }
    if ($failure) { throw $failure }
    if (-not $closed) { throw "Unresponsive gallery in $scene" }
    if ($code -ne 0) { throw "Nonzero window exit $code in $scene" }
}

Test-GalleryScene 'state:checkbox-states' {
    foreach ($pair in @(@('Unchecked','Off'),@('Checked','On'),@('Mixed','Indeterminate'),@('Disabled','On'))) {
        $element = Find-GalleryElement $pair[0]
        if ($element.Current.ControlType -ne [System.Windows.Automation.ControlType]::CheckBox) { throw "Checkbox role $($pair[0])" }
        $r = $element.Current.BoundingRectangle
        if ($r.Width -lt 40 -or $r.Height -lt 20 -or $r.IsEmpty) { throw "Bounds $($pair[0])" }
        if ((Get-GalleryToggle $element).Current.ToggleState.ToString() -ne $pair[1]) { throw "State $($pair[0])" }
        if ($element.Current.IsEnabled -eq ($pair[0] -eq 'Disabled')) { throw "Enabled $($pair[0])" }
    }
    $off = Find-GalleryElement 'Unchecked'
    $off.SetFocus()
    $null = Wait-GalleryState 'Checkbox focus' { $off.Current.HasKeyboardFocus }
    (Get-GalleryToggle $off).Toggle()
    $null = Wait-GalleryState 'Checkbox change' { (Get-GalleryToggle $off).Current.ToggleState.ToString() -eq 'On' }
    $disabled = Find-GalleryElement 'Disabled'
    try { (Get-GalleryToggle $disabled).Toggle() } catch [System.Windows.Automation.ElementNotEnabledException] {}
    Start-Sleep -Milliseconds 180
    if ((Get-GalleryToggle $disabled).Current.ToggleState.ToString() -ne 'On') { throw 'Disabled control accepted an action' }
    Write-Output 'UIA role, bounds, mixed, disabled, checked, focus and toggle passed'
}

Test-GalleryScene 'focused:input' {
    $field = Find-GalleryElement 'Enter your name'
    $email = Find-GalleryElement 'Your email'
    $field.SetFocus()
    $null = Wait-GalleryState 'Foreground input focus' {
        $field.Current.HasKeyboardFocus -and [BloodHeroTests.GalleryWindow]::GetForegroundWindow() -eq $hwnd
    }
    $provider = $field.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
    if ($provider.Current.Value -ne 'Ada Lovelace') { throw 'Initial value readback failed' }
    if ($provider.Current.IsReadOnly) { throw 'Editable input is read-only' }
    Start-Sleep -Milliseconds 180
    if (-not $field.Current.HasKeyboardFocus -or [BloodHeroTests.GalleryWindow]::GetForegroundWindow() -ne $hwnd) {
        throw 'Gallery input lost foreground focus before the oversized edit'
    }
    try {
        $provider.SetValue(('w' * 1024))
        throw 'Oversized edit was accepted'
    } catch [System.ArgumentException] {
        # The host must refuse the entire edit with E_INVALIDARG.
        if ($_.Exception.GetBaseException().HResult -ne -2147024809) { throw }
    }
    if ($provider.Current.Value -ne 'Ada Lovelace') { throw 'Oversized edit changed the field' }
    foreach ($s in @("Zo$([char]0xEB) Garc$([char]0xED)a", 'Busy', 'Invalid', '', 'Mira')) {
        $provider.SetValue($s)
        $null = Wait-GalleryState 'Replacement' { (Get-GalleryValue $field) -ceq $s }
        if ($field.Current.ItemStatus -ne '') { throw 'Text was interpreted as a status' }
        if ((Get-GalleryValue $email) -ne 'ada@example.com') { throw 'Adjacent field changed' }
        Start-Sleep -Milliseconds 100
    }
    # ValuePattern clients may move focus to their target before setting it.
    $email.SetFocus()
    $null = Wait-GalleryState 'New owner' {
        $email.Current.HasKeyboardFocus -and [BloodHeroTests.GalleryWindow]::GetForegroundWindow() -eq $hwnd
    }
    $email.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue('visitor@example.com')
    $null = Wait-GalleryState 'Other value' { (Get-GalleryValue $email) -eq 'visitor@example.com' }
    if ((Get-GalleryValue $field) -ne 'Mira') { throw 'Original field changed' }
    Write-Output 'UIA Unicode replacement, erase, data/status isolation and rejected edits passed'
}

Test-GalleryScene 'state:input-states' {
    $condition = [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty, 'Name')
    $fields = $window.FindAll($flags,$condition)
    if ($fields.Count -ne 4) { throw "Unexpected input count $($fields.Count)" }
    $states = @($fields|ForEach-Object {$_.Current.ItemStatus})
    if (($states -join '|') -ne '||Invalid|') { throw "Unexpected invalid field state $($states -join '|')" }
    if ($fields[3].Current.IsEnabled) { throw 'Disabled input was enabled' }
    if ((Get-GalleryValue $fields[2]) -ne 'Ada Lovelace') { throw 'Original text missing' }
    Write-Output 'UIA invalid state and disabled inputs passed'
}

Test-GalleryScene 'focused:modal' {
    $open = Find-GalleryElement 'Open Modal'
    $original = $open.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
    $id = ($open.GetRuntimeId() -join '/')
    Invoke-GalleryButton $open
    $button = Find-GalleryElement 'Close dialog'
    $null = Wait-GalleryState 'close button focus' { $button.Current.HasKeyboardFocus }
    if ($null -ne (Get-GalleryElement 'Open Modal')) { throw 'Background tree exposed' }
    $null = Find-GalleryElement 'Workspace name'
    Invoke-GalleryButton $button
    $restored = Find-GalleryElement 'Open Modal'
    $null = Wait-GalleryState 'restored focus' { $restored.Current.HasKeyboardFocus }
    if ($null -ne (Get-GalleryElement 'Workspace name')) { throw 'Dismissed dialog exposed' }
    if (($restored.GetRuntimeId() -join '/') -eq $id) { throw 'Provider lifetime was reused' }
    try { $original.Invoke() } catch [System.Windows.Automation.ElementNotAvailableException] {}
    Start-Sleep -Milliseconds 400
    if ($null -ne (Get-GalleryElement 'Workspace name')) { throw 'Stale client reopened the modal' }
    Write-Output 'UIA modal isolation, invocation and restored focus passed'
}

Test-GalleryScene 'state:button-variants' {
    $busy = Find-GalleryElement 'Pending'
    if ($busy.Current.ItemStatus -ne 'Busy' -or $busy.Current.IsEnabled) { throw 'Missing busy state' }
    Write-Output 'UIA busy state passed'
}
