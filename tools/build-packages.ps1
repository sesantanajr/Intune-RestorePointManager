<#
.SYNOPSIS
  Builds everything a release offers for download, in the folder "out".

.DESCRIPTION
  Input: out\bin\x64\RestorePointManager.exe and out\bin\arm64\RestorePointManager.exe.

  Output
    RestorePointManager-<architecture>.msi        Windows Installer package
    RestorePointManager-<architecture>.intunewin  The same package, ready for an Intune Win32 app
    Install-RestorePointManager.ps1               Downloads and installs the MSI of this version
    Intune-RestorePointManager.zip                All of the above, the policies and the other scripts
    SHA256SUMS.txt                                Hash of each file

  Needs PowerShell 7 on Windows and the .NET SDK, which gets WiX Toolset 5 from NuGet.
#>
[CmdletBinding()]
param(
    [ValidateSet('x64', 'arm64')]
    [string[]]$Architecture = @('x64', 'arm64'),

    # Other version numbers are only useful to test upgrades.
    [version]$Version,

    # Only the MSI packages.
    [switch]$MsiOnly
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = Split-Path $PSScriptRoot
$out = Join-Path $root 'out'
$repository = 'https://github.com/sesantanajr/Intune-RestorePointManager'
$wixVersion = '5.0.2'

if (-not $Version) {
    $manifest = Get-Content (Join-Path $root 'Cargo.toml') -Raw
    if ($manifest -notmatch '(?m)^version = "(\d+\.\d+\.\d+)"') { throw 'No version in Cargo.toml.' }
    $Version = $Matches[1]
}

function Invoke-Wix {
    & dotnet wix @args
    if ($LASTEXITCODE) { throw "wix $($args[0]) failed ($LASTEXITCODE)." }
}

function Get-MsiValue {
    param([string]$Path, [string[]]$Property)
    $installer = New-Object -ComObject WindowsInstaller.Installer
    $database = $installer.OpenDatabase($Path, 0)
    $values = @{ PackageCode = $database.SummaryInformation(0).Property(9) }
    foreach ($name in $Property) {
        $view = $database.OpenView("SELECT ``Value`` FROM ``Property`` WHERE ``Property`` = '$name'")
        [void]$view.Execute()
        $values[$name] = $view.Fetch().StringData(1)
        [void]$view.Close()
    }
    # The file stays open until every object is released.
    foreach ($object in $view, $database, $installer) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($object) }
    $values
}

function New-Zip {
    param([string]$Path, [Collections.IDictionary]$File, [IO.Compression.CompressionLevel]$Level = 'SmallestSize')
    $zip = [IO.Compression.ZipFile]::Open($Path, 'Create')
    try {
        foreach ($name in $File.Keys) {
            $entry = $zip.CreateEntry($name, $Level)
            $entry.LastWriteTime = [DateTimeOffset]'2026-01-01'
            $stream = $entry.Open()
            try { $stream.Write([IO.File]::ReadAllBytes($File[$name])) } finally { $stream.Dispose() }
        }
    }
    finally { $zip.Dispose() }
}

<#
  An .intunewin file is a zip with two files:
    IntuneWinPackage/Contents/IntunePackage.intunewin  A zip with the installer, encrypted with AES-256-CBC:
                                                       HMAC-SHA256 (32 bytes), initialization vector (16), content
    IntuneWinPackage/Metadata/Detection.xml            Keys and hashes (the fileEncryptionInfo of Microsoft Graph) and
                                                       the MSI properties that the Intune portal fills in
  ToolVersion is the version of the Microsoft Win32 Content Prep Tool whose format this follows.
#>
function New-IntuneWin {
    param([string]$Msi, [string]$Path)
    $work = Join-Path ([IO.Path]::GetTempPath()) "intunewin-$([guid]::NewGuid())"
    [void](New-Item $work -ItemType Directory)
    try {
        $content = Join-Path $work 'content.zip'
        New-Zip $content ([ordered]@{ (Split-Path $Msi -Leaf) = $Msi })
        $plain = [IO.File]::ReadAllBytes($content)

        $aes = [Security.Cryptography.Aes]::Create()
        $aes.KeySize = 256
        $macKey = [Security.Cryptography.RandomNumberGenerator]::GetBytes(32)
        $signed = [byte[]]($aes.IV + $aes.EncryptCbc($plain, $aes.IV))
        $mac = [Security.Cryptography.HMACSHA256]::HashData($macKey, $signed)
        $encrypted = Join-Path $work 'IntunePackage.intunewin'
        [IO.File]::WriteAllBytes($encrypted, [byte[]]($mac + $signed))

        $base64 = { param($bytes) [Convert]::ToBase64String($bytes) }
        $text = { param($value) [Security.SecurityElement]::Escape($value) }
        $values = Get-MsiValue $Msi ProductName, ProductCode, ProductVersion, UpgradeCode, Manufacturer
        $detection = Join-Path $work 'Detection.xml'
        Set-Content $detection -Encoding utf8NoBOM -Value @"
<ApplicationInfo xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" ToolVersion="1.8.7.0">
  <Name>$(& $text $values.ProductName)</Name>
  <UnencryptedContentSize>$($plain.Length)</UnencryptedContentSize>
  <FileName>IntunePackage.intunewin</FileName>
  <SetupFile>$(& $text (Split-Path $Msi -Leaf))</SetupFile>
  <EncryptionInfo>
    <EncryptionKey>$(& $base64 $aes.Key)</EncryptionKey>
    <MacKey>$(& $base64 $macKey)</MacKey>
    <InitializationVector>$(& $base64 $aes.IV)</InitializationVector>
    <Mac>$(& $base64 $mac)</Mac>
    <ProfileIdentifier>ProfileVersion1</ProfileIdentifier>
    <FileDigest>$(& $base64 ([Security.Cryptography.SHA256]::HashData($plain)))</FileDigest>
    <FileDigestAlgorithm>SHA256</FileDigestAlgorithm>
  </EncryptionInfo>
  <MsiInfo>
    <MsiProductCode>$($values.ProductCode)</MsiProductCode>
    <MsiProductVersion>$($values.ProductVersion)</MsiProductVersion>
    <MsiPackageCode>$($values.PackageCode)</MsiPackageCode>
    <MsiUpgradeCode>$($values.UpgradeCode)</MsiUpgradeCode>
    <MsiExecutionContext>System</MsiExecutionContext>
    <MsiRequiresLogon>false</MsiRequiresLogon>
    <MsiRequiresReboot>false</MsiRequiresReboot>
    <MsiIsMachineInstall>true</MsiIsMachineInstall>
    <MsiIsUserInstall>false</MsiIsUserInstall>
    <MsiIncludesServices>false</MsiIncludesServices>
    <MsiIncludesODBCDataSource>false</MsiIncludesODBCDataSource>
    <MsiContainsSystemRegistryKeys>false</MsiContainsSystemRegistryKeys>
    <MsiContainsSystemFolders>false</MsiContainsSystemFolders>
    <MsiPublisher>$(& $text $values.Manufacturer)</MsiPublisher>
  </MsiInfo>
</ApplicationInfo>
"@
        New-Zip $Path ([ordered]@{
                'IntuneWinPackage/Contents/IntunePackage.intunewin' = $encrypted
                'IntuneWinPackage/Metadata/Detection.xml'           = $detection
            }) NoCompression
    }
    finally { Remove-Item $work -Recurse -Force }
}

Push-Location $root
try {
    & dotnet tool restore | Out-Null
    if ($LASTEXITCODE) { throw 'WiX Toolset could not be restored from NuGet.' }
    Invoke-Wix extension add "WixToolset.Util.wixext/$wixVersion"
    foreach ($name in $Architecture) {
        $msi = Join-Path $out "RestorePointManager-$name.msi"
        Invoke-Wix build installer/Package.wxs -arch $name -ext WixToolset.Util.wixext -pdbtype none -o $msi `
            -d "Version=$Version" -d "Root=$root" -d "Exe=$(Join-Path $out "bin\$name\RestorePointManager.exe")"
        # ICE61 warns that the same version counts as an upgrade, which is intended (see Package.wxs).
        Invoke-Wix msi validate -sice ICE61 $msi
        Write-Host "Built $msi"
    }
    if ($MsiOnly) { return }

    $packages = foreach ($name in $Architecture) {
        $msi = Join-Path $out "RestorePointManager-$name.msi"
        $intuneWin = [IO.Path]::ChangeExtension($msi, 'intunewin')
        Remove-Item $intuneWin -ErrorAction Ignore
        New-IntuneWin $msi $intuneWin
        $msi, $intuneWin
    }

    # The install script only accepts exactly these packages.
    $script = Get-Content 'scripts/Install-RestorePointManager.template.ps1' -Raw
    $script = $script.Replace('__VERSION__', $Version)
    foreach ($name in 'x64', 'arm64') {
        $msi = Join-Path $out "RestorePointManager-$name.msi"
        $hash = if (Test-Path $msi) { (Get-FileHash $msi -Algorithm SHA256).Hash.ToLowerInvariant() } else { '' }
        $script = $script.Replace("__SHA256_$($name.ToUpperInvariant())__", $hash)
    }
    $install = Join-Path $out 'Install-RestorePointManager.ps1'
    [IO.File]::WriteAllText($install, $script)

    $files = [ordered]@{}
    foreach ($path in $packages) { $files["installers/$(Split-Path $path -Leaf)"] = $path }
    $files['scripts/Install-RestorePointManager.ps1'] = $install
    foreach ($name in 'Detect', 'Uninstall') {
        $file = "scripts/$name-RestorePointManager.ps1"
        $files[$file] = Join-Path $root $file
    }
    foreach ($path in Get-ChildItem 'policies' -Recurse -File | Sort-Object FullName) {
        $files[[IO.Path]::GetRelativePath($root, $path.FullName).Replace('\', '/')] = $path.FullName
    }
    foreach ($name in 'README.md', 'README.pt-BR.md', 'CHANGELOG.md', 'LICENSE') { $files[$name] = Join-Path $root $name }
    $zip = Join-Path $out 'Intune-RestorePointManager.zip'
    Remove-Item $zip -ErrorAction Ignore
    $inside = [ordered]@{}
    foreach ($name in $files.Keys) { $inside["Intune-RestorePointManager-$Version/$name"] = $files[$name] }
    New-Zip $zip $inside

    $sums = foreach ($path in $packages + $install + $zip) {
        "$((Get-FileHash $path -Algorithm SHA256).Hash.ToLowerInvariant())  $(Split-Path $path -Leaf)"
    }
    [IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), ($sums -join "`n") + "`n")
    Write-Host "Version $Version of $repository`n$($sums -join "`n")"
}
finally { Pop-Location }
