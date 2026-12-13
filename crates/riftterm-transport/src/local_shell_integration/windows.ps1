# Run after profiles, without changing them or replacing their prompt output.
if ($ExecutionContext.SessionState.LanguageMode -eq 'FullLanguage' -and
    -not (Get-Variable -Name __RiftTermDirectoryPrompt -Scope Global -ErrorAction Ignore)) {
    $global:__RiftTermDirectoryPrompt = $function:prompt
    function global:prompt {
        $riftFailed = -not $global:?
        # Restore failure immediately before calling the saved prompt. Ignore
        # avoids adding a synthetic error to the user's $Error collection.
        # These built-ins do not change LASTEXITCODE; leave it entirely to the
        # original prompt, including when it is unset under StrictMode.
        if ($riftFailed) { Write-Error 'RiftTerm prompt status' -ErrorAction Ignore }
        $riftPrompt = $global:__RiftTermDirectoryPrompt.Invoke()
        $riftReport = ''
        if ($PWD.Provider.Name -eq 'FileSystem') {
            $riftReport = "$([char]27)]9;9;$($PWD.ProviderPath)$([char]7)"
        }
        # Let the PowerShell host render Unicode; Console.Write can encode through
        # the legacy console code page on Windows PowerShell 5.1.
        "$riftReport$riftPrompt"
    }
}
