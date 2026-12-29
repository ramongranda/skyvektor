param([switch]$InvokeOnce, [switch]$Broker)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$fixture = {
    $ErrorActionPreference = 'Stop'
Add-Type -ReferencedAssemblies System.Windows.Forms,System.Drawing -TypeDefinition @'
using System;
using System.Threading;
using System.Windows.Forms;
public static class Checkout {
    public static volatile int Count;
    public static IntPtr Handle;
    static ManualResetEvent Ready = new ManualResetEvent(false);
    public static void Start() {
        var worker = new Thread(() => {
            var form = new Form { Text = "SkyVektor checkout" };
            var box = new FlowLayoutPanel { Dock = DockStyle.Fill };
            var button = new Button { AccessibleName = "Add to cart", Text = "Add to cart", AutoSize = true };
            var counter = new Label { Text = "Count 0" };
            button.Click += (sender, args) => { counter.Text = "Count " + (++Count); Console.WriteLine(Count); };
            box.Controls.Add(button);
            box.Controls.Add(counter);
            box.Controls.Add(new TextBox { PasswordChar = '*', Text = "fixture-sentinel" });
            box.Controls.Add(new Button { AccessibleName = "Pay", Text = "Pay" });
            form.Controls.Add(box);
            form.Shown += (s,e) => { Handle = form.Handle; Ready.Set(); };
            Application.Run(form);
        });
        worker.IsBackground = true;
        worker.SetApartmentState(ApartmentState.STA);
        worker.Start();
        if (!Ready.WaitOne(5000)) throw new TimeoutException();
    }
}
'@
[Checkout]::Start()

[Console]::WriteLine([Checkout]::Handle.ToInt64())
Start-Sleep -Seconds 25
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
        if ($item.Current.ControlType -in @([System.Windows.Automation.ControlType]::Button,
                                           [System.Windows.Automation.ControlType]::Text)) {
            [pscustomobject]@{Key=$item.Current.Name; Element=$item}
        }
    }
}
$items = @(Get-CheckoutControls)
foreach ($key in @('Add to cart','Pay','protected','Count 0')) {
    if (@($items | Where-Object { $_.Key -eq $key }).Count -ne 1) { throw "Missing or ambiguous expected control $key among $($items.Count) items" }
}
'{"status":"inspected","backend":"uia","protected":true,"counter":0}'
if ($Broker) { $InvokeOnce = [Console]::ReadLine() -ceq "approve" }
if ($InvokeOnce) {
    $buttons = @(Get-CheckoutControls | Where-Object { $_.Key -eq 'Add to cart' })
    if ($buttons.Count -ne 1 -or ($items | Where-Object { $_.Key -eq 'Count 0' }).Element.Current.Name -ne 'Count 0' -or
        !$buttons[0].Element.Current.IsEnabled -or
        $buttons[0].Element.Current.ControlType -ne [System.Windows.Automation.ControlType]::Button) { throw 'stale' }
    $buttons[0].Element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
    $effect = $child.StandardOutput.ReadLineAsync()
    for ($i=0; $i -lt 50; $i++) {
        if ($effect.IsCompleted -and $effect.Result -eq "1" -and @(Get-CheckoutControls | Where-Object { $_.Key -eq 'Count 1' }).Count -eq 1) {
            '{"status":"verified","counter":1}'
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
