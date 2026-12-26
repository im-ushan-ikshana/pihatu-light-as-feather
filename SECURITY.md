# Security policy

## Supported versions

Security fixes are provided for the latest release.

## Reporting a vulnerability

Please do not report security vulnerabilities in public issues. Send an email to
[ushan.ikshana.here@gmail.com](mailto:ushan.ikshana.here@gmail.com) instead, and include

- the affected version,
- a description of the problem and its impact,
- steps to reproduce it.

Do not include real passwords or other personal text. You will be informed when the report has been reviewed and when a
fix is available.

## Scope

Examples of issues that are in scope:

- Processing or storing input from a field that is marked as a password field
- User input being written to disk, logs or error messages
- Access to the network, files, the registry or other processes from within the Studio sandbox
- Crashes or code execution in applications that load the keyboard
- Privilege escalation through the installer or installed files
- Characters or text that make Pihatu produce unexpected output, or that are executed or interpreted as HTML on the website

## Known limitations

- Pihatu cannot recognise password fields that the application does not mark as such.
- Pihatu erases its own buffers. Text that has been passed to an application or to Windows is outside its control.
- The installers are not code-signed yet. Compare the SHA-256 checksum of your download with the one on the website:
  `Get-FileHash Pihatu-*.msi`

The security design is described in the [README](README.md#privacy-and-security).
