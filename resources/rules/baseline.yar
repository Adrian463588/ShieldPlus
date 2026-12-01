/*
 * ShieldPlus Baseline YARA-X Ruleset
 * Multi-condition structural indicators designed to avoid false positives on benign documents.
 */

rule ShieldPlus_Suspicious_Encoded_PowerShell
{
    meta:
        description = "Detects obfuscated PowerShell launcher combining hidden execution and base64 decoding"
        severity = "high"
        author = "ShieldPlus Security Engineering"

    strings:
        $ps1 = "powershell" nocase ascii wide
        $ps2 = "pwsh" nocase ascii wide
        $enc = "-EncodedCommand" nocase ascii wide
        $enc_short = " -enc " nocase ascii wide
        $b64 = "FromBase64String" nocase ascii wide
        $iex = "Invoke-Expression" nocase ascii wide
        $hidden = "-WindowStyle Hidden" nocase ascii wide

    condition:
        filesize < 2MB and
        ($ps1 or $ps2) and
        ($enc or $enc_short) and
        ($b64 or $iex or $hidden)
}

rule ShieldPlus_Suspicious_Script_Downloader
{
    meta:
        description = "Detects living-off-the-land download-and-execute chains in script payloads"
        severity = "high"
        author = "ShieldPlus Security Engineering"

    strings:
        $certutil = "certutil" nocase ascii wide
        $urlcache = "-urlcache" nocase ascii wide
        $bits = "bitsadmin" nocase ascii wide
        $transfer = "/transfer" nocase ascii wide
        $mshta = "mshta" nocase ascii wide
        $http = "http://" nocase ascii wide
        $https = "https://" nocase ascii wide
        $exec1 = "Start-Process" nocase ascii wide
        $exec2 = "WScript.Shell" nocase ascii wide
        $exec3 = "ShellExecute" nocase ascii wide

    condition:
        filesize < 2MB and
        (
            ($certutil and $urlcache and ($http or $https)) or
            ($bits and $transfer and ($http or $https)) or
            ($mshta and ($http or $https) and ($exec1 or $exec2 or $exec3))
        )
}

rule ShieldPlus_Ransom_Note_High_Confidence_Markers
{
    meta:
        description = "Detects high-confidence multi-phrase extortion note structures"
        severity = "critical"
        author = "ShieldPlus Security Engineering"

    strings:
        $m1 = "all your files have been encrypted" nocase ascii wide
        $m2 = "your personal id" nocase ascii wide
        $m3 = "decrypt your files" nocase ascii wide
        $m4 = "send bitcoin" nocase ascii wide
        $m5 = "tor browser" nocase ascii wide

    condition:
        filesize < 256KB and 3 of ($m*)
}

rule ShieldPlus_Eicar_Heuristic_Test_Pattern
{
    meta:
        description = "Detects ShieldPlus non-destructive verification marker without literal EICAR byte sequence"
        severity = "medium"
        author = "ShieldPlus Security Engineering"

    strings:
        $hdr = "SHIELDPLUS-SAFE-VERIFICATION-MARKER" ascii
        $sub = "SIMULATED-DETECTION-TEST-ONLY" ascii

    condition:
        filesize < 16KB and all of them
}
