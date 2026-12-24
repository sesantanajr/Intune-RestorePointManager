#Requires -Version 5.1
<#
.SYNOPSIS
    Regenerates tests\data\dotnet-formats.tsv: date and time formats rendered by .NET Framework itself.

.DESCRIPTION
    Run it in Windows PowerShell 5.1 (not PowerShell 7). The Rust unit test dotnet::tests::identical_to_dotnet
    compares the engine with every line. The random formats use a fixed seed, so the file is reproducible.
#>
[CmdletBinding()]
param([string]$OutFile)

$ErrorActionPreference = 'Stop'
if (-not $OutFile) { $OutFile = Join-Path (Split-Path -Parent $PSScriptRoot) 'tests\data\dotnet-formats.tsv' }
if ($PSVersionTable.PSEdition -eq 'Core') { throw 'Run this in Windows PowerShell 5.1.' }
$inv = [Globalization.CultureInfo]::InvariantCulture
$dates = @(
    '2026-12-12T14:30:05.1234567', '2026-01-02T03:04:05.0000000', '2024-02-29T00:00:00.1000000', '2026-07-05T12:00:59.0100000',
    '2031-10-19T23:59:59.9999999', '2026-05-01T11:09:00.0000100'
) | ForEach-Object { [datetime]::SpecifyKind([datetime]::ParseExact($_, 'yyyy-MM-ddTHH:mm:ss.fffffff', $inv), 'Local') }
$formats = [Collections.Generic.List[string]]@(
    'yyyy-MM-dd', 'dd/MM/yyyy', 'dd-MM-yy', 'MM/dd/yyyy', 'yyyyMMdd', 'd MMM yyyy', 'dddd, d MMMM', 'ddd', 'dddd', 'ddddd', 'MMM', 'MMMM', 'MMMMM',
    'HH:mm', 'HH:mm:ss', "HH'h'mm", 'HHmm', 'h:mm tt', 'hh:mm t', 'hh tt', 'H', 'HHH', 'mmm', 'sss', 'hhh', 'ss.fff', 'ss.FFF', 'ss.FFFFFFF', 'ss.fffffff',
    'ss.ffffffff', 'y', 'yy', 'yyy', 'yyyy', 'yyyyy', 'yyyyyy', '%y', '%M', '%d', '%h', '%H', '%m', '%s', '%t', '%f', '%F', '%z', '%K', '%g', '%:', '%/', '%%', '%', '%x',
    'z', 'zz', 'zzz', 'zzzz', 'K', 'KK', 'g', 'gg', 'ggg', '\d\d', 'dd\', 'yyyy\-MM', "'day' dd", "'open", '"quoted" HH', "'it''s' dd", "'a\'b' dd", '""', "''", 'x', 'xx', '-', '/', ':',
    'yyyy.MM.dd HH.mm', 'dd de MMMM', 'dd/MM/yyyy HH:mm:ss zzz', 'Q', 'd.M.yyyy', '[yyyy]', '{0}', 'yyyy MM dd', 'tt', 't', 'T'
)
foreach ($c in [char[]]'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ') { $formats.Add([string]$c) }
$random = New-Object Random 365
$pieces = @('d', 'dd', 'ddd', 'dddd', 'M', 'MM', 'MMM', 'MMMM', 'y', 'yy', 'yyyy', 'H', 'HH', 'h', 'hh', 'm', 'mm', 's', 'ss', 'f', 'fff', 'F', 'FFF', 't', 'tt', 'z', 'zz', 'zzz', 'K', 'g',
    ':', '/', '-', '.', ' ', '_', "'txt'", '"q"', '\\', '\d', '%', 'h', 'x', ',', '(', ')', "'")
for ($i = 0; $i -lt 600; $i++) {
    $n = $random.Next(2, 9)
    $formats.Add((-join (1..$n | ForEach-Object { $pieces[$random.Next($pieces.Count)] })))
}
$lines = New-Object Collections.Generic.List[string]
$lines.Add('# Local time with offset <TAB> format <TAB> DateTime.ToString(format, InvariantCulture) in .NET Framework ("!" = FormatException)')
$seen = New-Object 'Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
foreach ($format in $formats) {
    if (-not $seen.Add($format) -or $format -match "[`t`r`n]") { continue }
    foreach ($date in $dates) {
        try { $text = $date.ToString($format, $inv) } catch [FormatException] { $text = '!' } catch { $text = '!' }
        $lines.Add(('{0}{1}{2}{1}{3}' -f $date.ToString('yyyy-MM-ddTHH:mm:ss.fffffffzzz', $inv), "`t", $format, $text))
    }
}
[IO.File]::WriteAllText($OutFile, ($lines -join "`n") + "`n", (New-Object Text.UTF8Encoding($false)))
"$($lines.Count - 1) cases written to $OutFile"
