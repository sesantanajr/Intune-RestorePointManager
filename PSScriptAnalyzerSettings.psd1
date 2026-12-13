@{
    Severity     = @('Error', 'Warning')
    ExcludeRules = @(
        # Scripts run unattended by Intune; Write-Output is used for the Intune output column.
        'PSAvoidUsingWriteHost'
    )
    Rules        = @{
        PSUseCompatibleSyntax = @{
            Enable         = $true
            TargetVersions = @('5.1')
        }
    }
}
