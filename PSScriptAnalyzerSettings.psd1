@{
    Severity     = @('Error', 'Warning')
    ExcludeRules = @(
        # Progress of the build and of the tests.
        'PSAvoidUsingWriteHost'
        # Internal functions, never used interactively.
        'PSUseShouldProcessForStateChangingFunctions'
        # Files are UTF-8 without a byte order mark. The scripts for Windows PowerShell 5.1 are ASCII.
        'PSUseBOMForUnicodeEncodedFile'
    )
}
