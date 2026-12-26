# Security

A keyboard sees everything that is typed. So a report about Pihatu's security or privacy comes before everything
else.

## Reporting a problem

Please **do not open an issue**. Use [Report a vulnerability](../../security/advisories/new) instead, which only the
maintainers can see. Say which version it is about, what happens, and how to make it happen. Please leave out anything
you have actually typed.

You will be told when it has been read, what comes of it, and when a fixed version is out. Fixes are made for the
latest version only.

## What counts

- Pihatu composing, keeping or passing on what is typed into a password field that is marked as one
- Anything typed that ends up on the disk, in a log, or in an error message
- A way for Studio's window to reach the network, files, the registry or other programs from inside its sandbox
- A way to make the keyboard crash or run something in the application it is loaded into
- A way to gain rights through the installer, or through what it installs

## What is known

- An application that does not mark its password field as one cannot be recognised.
- Pihatu erases its own buffers. Text handed to an application or to Windows is copied by them, and those copies are
  out of its reach.
- The installer is not signed yet. Compare its SHA-256 with the one on the website, or the one published with the release:
  `Get-FileHash Pihatu-*.msi`

How Pihatu protects what you type is described in the [README](README.md#privacy-and-security).
