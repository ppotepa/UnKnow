# How gate.ps1 runs its processes (decision 496): a thread budget shared by the test binaries, the heaviest first by the
# times of earlier runs, everything below normal priority, and processor seconds counted for every step. Dot-sourced by
# gate.ps1; no side effects until a function is called.

$Invariant = [Globalization.CultureInfo]::InvariantCulture

# --- processor seconds -------------------------------------------------------------------------------------------------
# A job object counts the processor time of this process and of every process it starts, the ended ones too.
$script:CpuJob = [IntPtr]::Zero

function Start-CpuMeter {
    try {
        if (-not ('GateJob' -as [type])) {
            Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class GateJob {
    [DllImport("kernel32.dll")] static extern IntPtr CreateJobObjectW(IntPtr a, IntPtr n);
    [DllImport("kernel32.dll")] static extern bool AssignProcessToJobObject(IntPtr j, IntPtr p);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("kernel32.dll")] static extern bool QueryInformationJobObject(IntPtr j, int cls, long[] info, int len, IntPtr ret);
    public static IntPtr Start() {
        IntPtr job = CreateJobObjectW(IntPtr.Zero, IntPtr.Zero);
        return job != IntPtr.Zero && AssignProcessToJobObject(job, GetCurrentProcess()) ? job : IntPtr.Zero;
    }
    // JOBOBJECT_BASIC_ACCOUNTING_INFORMATION: user and kernel time are its first two 64-bit fields, in 100 ns.
    public static double Seconds(IntPtr job) {
        long[] info = new long[6];
        return QueryInformationJobObject(job, 1, info, 48, IntPtr.Zero) ? (info[0] + info[1]) / 1e7 : -1;
    }
}
'@
        }
        $script:CpuJob = [GateJob]::Start()
    }
    catch { $script:CpuJob = [IntPtr]::Zero }
}

# The processor seconds used so far, or -1 when they cannot be counted.
function Get-CpuSeconds {
    if ($script:CpuJob -eq [IntPtr]::Zero) { return -1.0 }
    return [GateJob]::Seconds($script:CpuJob)
}

function Format-Cost([double]$Wall, [double]$CpuBefore) {
    $text = 'wall {0:0} s' -f $Wall
    $now = Get-CpuSeconds
    if ($CpuBefore -ge 0 -and $now -ge 0) { $text += ', cpu {0:0} s' -f ($now - $CpuBefore) }
    $text
}

# --- the pool ----------------------------------------------------------------------------------------------------------
# Runs the items: at most $MaxAtOnce processes, and the sum of their Threads within $Budget. Items are taken in the order
# given: the first one that fits starts; when nothing runs, the first one starts whatever it asks. Each finished item is
# written to the pipeline as Item, Code, Text (stdout then stderr), Error, Wall and Cpu seconds.
function Invoke-Pool([object[]]$Items, [int]$Budget, [int]$MaxAtOnce = 64) {
    $pending = New-Object System.Collections.Generic.List[object]
    foreach ($i in @($Items)) { $pending.Add($i) }
    $running = New-Object System.Collections.Generic.List[object]
    $used = 0
    try {
    while ($pending.Count -gt 0 -or $running.Count -gt 0) {
        while ($pending.Count -gt 0 -and $running.Count -lt $MaxAtOnce) {
            $at = -1
            for ($k = 0; $k -lt $pending.Count; $k++) { if ($used + $pending[$k].Threads -le $Budget) { $at = $k; break } }
            if ($at -lt 0) { if ($running.Count -gt 0) { break }; $at = 0 }
            $item = $pending[$at]; $pending.RemoveAt($at)
            try {
                $psi = [Diagnostics.ProcessStartInfo]::new($item.Exe, $item.Arguments)
                $psi.WorkingDirectory = $item.Dir
                $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.UseShellExecute = $false
                foreach ($name in @($item.Env.Keys)) { $psi.Environment[$name] = [string]$item.Env[$name] }
                $clock = [Diagnostics.Stopwatch]::StartNew()
                $p = [Diagnostics.Process]::Start($psi)
                try { $p.PriorityClass = 'BelowNormal' } catch { }
                # Listed at once, so that it is stopped whatever happens from here on.
                $entry = [pscustomobject]@{ Item = $item; Process = $p; Out = $null; Err = $null; Clock = $clock }
                $running.Add($entry)
                $used += $item.Threads
                $entry.Err = $p.StandardError.ReadToEndAsync()
                if ($item.LiveLog) {
                    # Sequential runs with -Evidence: the rows reach the live file as the binary prints them.
                    $live = [IO.StreamWriter]::new([string]$item.LiveLog, $true)
                    $live.AutoFlush = $true
                    $buffer = [Text.StringBuilder]::new()
                    try {
                        $live.WriteLine("== $($item.Label)")
                        while ($null -ne ($line = $p.StandardOutput.ReadLine())) { [void]$buffer.AppendLine($line); $live.WriteLine($line) }
                    } finally { $live.Dispose() }
                    $entry.Out = [Threading.Tasks.Task]::FromResult($buffer.ToString())
                }
                else { $entry.Out = $p.StandardOutput.ReadToEndAsync() }
            }
            catch {
                [pscustomobject]@{ Item = $item; Code = -1; Text = ''; Error = "cannot run $($item.Label) ($($item.Exe)): $($_.Exception.Message)"; Wall = 0.0; Cpu = 0.0 }
            }
        }
        $done = @($running | Where-Object { $_.Process.HasExited })
        if ($done.Count -eq 0) { if ($running.Count -gt 0) { Start-Sleep -Milliseconds 100 }; continue }
        foreach ($r in $done) {
            $r.Process.WaitForExit()
            [void]$running.Remove($r)
            $used -= $r.Item.Threads
            $text = $r.Out.Result + $r.Err.Result
            [pscustomobject]@{ Item = $r.Item; Code = $r.Process.ExitCode; Text = $text; Error = $null
                Wall = $r.Clock.Elapsed.TotalSeconds; Cpu = $r.Process.TotalProcessorTime.TotalSeconds }
            $r.Process.Dispose()
        }
    }
    }
    finally {
        # An exception (of the gate or of whoever reads the results) leaves no child behind: only those started here.
        foreach ($r in $running) {
            if (-not $r.Process.HasExited) { try { $r.Process.Kill($true) } catch { Write-Host "gate: could not stop process $($r.Process.Id): $_" } }
        }
    }
}

# --- times of earlier runs ---------------------------------------------------------------------------------------------
# One file in the target folder: a row per test (seconds) and a row per binary with an empty test name (wall and
# processor seconds). -Times writes it; every run reads it for the order and the threads of the binaries.
$TimesHeader = "package`tkind`ttarget`ttest`tseconds`tcpu_seconds"

function Read-TimesFile([string]$Path) {
    $map = @{}
    if (-not $Path -or -not (Test-Path -LiteralPath $Path)) { return $map }
    foreach ($line in (Get-Content -LiteralPath $Path -Encoding utf8 | Select-Object -Skip 1)) {
        $c = $line.Split("`t")
        if ($c.Count -lt 6) { continue }
        $key = "$($c[0])`t$($c[1])`t$($c[2])"
        if (-not $map.ContainsKey($key)) { $map[$key] = [pscustomobject]@{ Sum = 0.0; Longest = 0.0; Cpu = 0.0; Rows = [ordered]@{} } }
        $e = $map[$key]
        $e.Rows[$c[3]] = $line
        $secs = 0.0; $cpu = 0.0
        $has = [double]::TryParse($c[4], [Globalization.NumberStyles]::Float, $Invariant, [ref]$secs)
        if ($c[3] -eq '') { if ([double]::TryParse($c[5], [Globalization.NumberStyles]::Float, $Invariant, [ref]$cpu)) { $e.Cpu = $cpu } }
        elseif ($has) { $e.Sum += $secs; if ($secs -gt $e.Longest) { $e.Longest = $secs } }
    }
    $map
}

# Writes what this run measured over what the file held: a binary run now replaces its own binary row and the rows of
# the tests it ran; rows of binaries and tests not run now (a smaller scope, a skipped slow test) stay.
function Save-TimesFile([string]$Path, [object[]]$Binaries, [object[]]$Tests) {
    $map = Read-TimesFile $Path
    $put = {
        param($key, $name, $line)
        if (-not $map.ContainsKey($key)) { $map[$key] = [pscustomobject]@{ Rows = [ordered]@{} } }
        $map[$key].Rows[$name] = $line
    }
    foreach ($b in @($Binaries)) {
        $key = "$($b.Package)`t$($b.Kind)`t$($b.Target)"
        & $put $key '' ("$key`t`t{0}`t{1}" -f $b.Wall.ToString('0.###', $Invariant), $b.Cpu.ToString('0.###', $Invariant))
    }
    foreach ($t in @($Tests | Where-Object { $null -ne $_.Seconds })) {
        $key = "$($t.Package)`t$($t.Kind)`t$($t.Target)"
        & $put $key $t.Test ("$key`t$($t.Test)`t{0}`t" -f $t.Seconds.ToString('0.###', $Invariant))
    }
    $lines = @($TimesHeader) + @(foreach ($k in (@($map.Keys) | Sort-Object)) { $map[$k].Rows.Values })
    $lines | Set-Content -LiteralPath $Path -Encoding utf8
}

# Without a record these packages are taken first, in this order (masterplan, "Test speed").
$HeavyPackages = @('app-headless', 'town', 'lingua', 'app-game')

# The times of a binary without the tests left out; its processor seconds were measured with whatever ran then.
function Get-TimesWithout($Entry, $LeftOut) {
    $sum = 0.0; $longest = 0.0
    foreach ($name in $Entry.Rows.Keys) {
        $secs = 0.0
        if ($name -eq '' -or $LeftOut.Contains($name)) { continue }
        if ([double]::TryParse($Entry.Rows[$name].Split("`t")[4], [Globalization.NumberStyles]::Float, $Invariant, [ref]$secs)) {
            $sum += $secs; if ($secs -gt $longest) { $longest = $secs }
        }
    }
    [pscustomobject]@{ Sum = $sum; Longest = $longest; Cpu = 0.0 }
}

# The weight (seconds, larger runs first) and the threads of one test binary.
function Get-BinaryShare($Binary, [hashtable]$Times, [int]$Budget) {
    $e = $Times["$($Binary.Package)`t$($Binary.Kind)`t$($Binary.Target)"]
    # What is left out of this run counts neither for the weight nor for the threads.
    if ($e -and $Binary.LeftOut) { $e = Get-TimesWithout $e $Binary.LeftOut }
    $most = [Math]::Max(1, [int][Math]::Ceiling($Budget * 0.6))
    if ($e -and ($e.Cpu -gt 0 -or $e.Sum -gt 0)) {
        $weight = if ($e.Cpu -gt 0) { $e.Cpu } else { $e.Sum }
        # As many threads as the binary can keep busy: all its seconds beside its longest test.
        $busy = if ($e.Longest -gt 0) { [int][Math]::Ceiling($e.Sum / $e.Longest) } elseif ($weight -lt 5) { 1 } else { 2 }
        if ($weight -lt 2) { $busy = 1 }
        return [pscustomobject]@{ Weight = [double]$weight; Threads = [Math]::Max(1, [Math]::Min($most, $busy)) }
    }
    $at = [Array]::IndexOf($HeavyPackages, [string]$Binary.Package)
    if ($at -ge 0) { return [pscustomobject]@{ Weight = 1000.0 - $at; Threads = [Math]::Max(1, [Math]::Min($most, 4)) } }
    return [pscustomobject]@{ Weight = 1.0; Threads = [Math]::Max(1, [Math]::Min($Budget, 2)) }
}

# Each planned binary runs, the heaviest first, at most $Parallelism at a time (1 is sequential) and with --test-threads
# whose sum stays within the budget; results stream out as they finish.
function Invoke-BinaryRuns([object[]]$Bins, [string]$TestArgs, [string]$LiveLog, [int]$Parallelism, [bool]$Bootstrap = $false) {
    $bins = @($Bins)
    if ($bins.Count -eq 0) { return }
    $times = Read-TimesFile $script:TimesPath
    $items = @(foreach ($b in $bins) {
            $share = Get-BinaryShare $b $times $script:Budget
            $threads = if ($Parallelism -eq 1) { $script:Budget } else { $share.Threads }
            $environment = @{ CARGO_MANIFEST_DIR = $b.Dir }
            # libtest takes -Z unstable-options (for --report-time) on a stable toolchain only with this variable.
            if ($Bootstrap) { $environment.RUSTC_BOOTSTRAP = '1' }
            [pscustomobject]@{ Exe = $b.Exe; Arguments = "$TestArgs$($b.SkipArgs) --test-threads=$threads"; Dir = $b.Dir; Env = $environment
                Threads = $threads; Label = $b.Name; LiveLog = $LiveLog; Artifact = $b; Weight = $share.Weight; Name = $b.Name }
        }) | Sort-Object -Property @{ Expression = 'Weight'; Descending = $true }, Name
    Invoke-Pool $items $script:Budget $Parallelism | ForEach-Object {
        [pscustomobject]@{ Artifact = $_.Item.Artifact; Code = $_.Code; Text = $_.Text; Error = $_.Error; Wall = $_.Wall; Cpu = $_.Cpu }
    }
}
