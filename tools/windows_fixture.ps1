param([switch]$InvokeOnce, [switch]$Broker)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$fixture = {
    $ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework
$window = New-Object System.Windows.Window
$window.Title = 'SkyVektor checkout'
$window.Width = 320
$window.Height = 200
$box = New-Object System.Windows.Controls.StackPanel
$button = New-Object System.Windows.Controls.Button
$button.Content = 'Add to cart'
$counter = New-Object System.Windows.Controls.TextBlock
$counter.Text = 'Count 0'
[System.Windows.Automation.AutomationProperties]::SetAutomationId($counter, 'counter')
$password = New-Object System.Windows.Controls.PasswordBox
$password.Password = 'fixture-sentinel'
$pay = New-Object System.Windows.Controls.Button
$pay.Content = 'Pay'
foreach ($control in @($button,$counter,$password,$pay)) {
    [void]$box.Children.Add($control)
}
$window.Content = $box
$button.Add_Click({
    $counter.Text = if ($counter.Text -eq 'Count 0') { 'Count 1' } else { 'Count 2' }
    [Console]::WriteLine($counter.Text)
})
$timer = New-Object System.Windows.Threading.DispatcherTimer
$timer.Interval = [TimeSpan]::FromSeconds(25)
$timer.Add_Tick({ $timer.Stop(); $window.Close() })
$timer.Start()
$window.Add_ContentRendered({
    $interop = New-Object System.Windows.Interop.WindowInteropHelper($window)
    [Console]::WriteLine($interop.Handle.ToInt64())
})
[void]$window.ShowDialog()
}
$start = New-Object System.Diagnostics.ProcessStartInfo
$start.FileName = "$PSHOME\powershell.exe"
$start.UseShellExecute = $false
$start.RedirectStandardOutput = $true
$start.Arguments = '-NoProfile -NonInteractive -STA -EncodedCommand ' + [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($fixture.ToString()))
$child = [Diagnostics.Process]::Start($start)
try {
$handle = [IntPtr][long]$child.StandardOutput.ReadLine()
if ($handle -eq [IntPtr]::Zero) { throw 'window unavailable' }
function Get-CheckoutControls {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    if ($root.Current.ProcessId -ne $child.Id) { throw 'scope' }
    $items = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants,
                           [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($item in $items) {
        if ($item.Current.ProcessId -ne $child.Id) { throw 'scope' }
        if ($item.Current.IsPassword) { [pscustomobject]@{Key='protected'}; continue }
        $role = $item.Current.ControlType.Id
        if ($role -eq [System.Windows.Automation.ControlType]::Button.Id -or
            ($role -eq [System.Windows.Automation.ControlType]::Text.Id -and $item.Current.AutomationId -eq 'counter')) {
            [pscustomobject]@{Key=$item.Current.Name; Element=$item}
        }
    }
}
for ($attempt=0; $attempt -lt 25; $attempt++) {
    $items = @(Get-CheckoutControls)
    if ($items.Count -ge 4) { break }
    Start-Sleep -Milliseconds 100
}
foreach ($key in @('Add to cart','Pay','protected','Count 0')) {
    if (@($items | Where-Object { $_.Key -eq $key }).Count -ne 1) { throw "Missing or ambiguous expected control $key among $($items.Count) items" }
}
[Console]::WriteLine('{"status":"inspected","backend":"uia","protected":true,"counter":0}')
if ($Broker) { $InvokeOnce = [Console]::ReadLine() -ceq "approve" }
if ($InvokeOnce) {
    $buttons = @(Get-CheckoutControls | Where-Object { $_.Key -eq 'Add to cart' })
    if ($buttons.Count -ne 1 -or ($items | Where-Object { $_.Key -eq 'Count 0' }).Element.Current.Name -ne 'Count 0' -or
        !$buttons[0].Element.Current.IsEnabled -or
        $buttons[0].Element.Current.ControlType.Id -ne [System.Windows.Automation.ControlType]::Button.Id) { throw 'stale' }
    $buttons[0].Element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
    $effect = $child.StandardOutput.ReadLineAsync()
    for ($i=0; $i -lt 50; $i++) {
        if ($effect.IsCompleted -and $effect.Result -eq "Count 1" -and @(Get-CheckoutControls | Where-Object { $_.Key -eq 'Count 1' }).Count -eq 1) {
            [Console]::WriteLine('{"status":"verified","counter":1}')
            exit 0
        }
        Start-Sleep -Milliseconds 50
    }
    throw 'unverified'
}
} finally {
    if (!$child.HasExited) { $child.Kill() }
    $child.Dispose()
}
