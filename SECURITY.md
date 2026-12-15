# Security Policy

## Supported Versions

Only the latest release gets security fixes.

## Report a Vulnerability

Do not open a public issue for a vulnerability.

1. Open the [Security tab](https://github.com/Jumas/polishkeys/security) of this repository.
2. Click "Report a vulnerability".
3. Describe the problem, the affected version, and the steps to reproduce it.

polishkeys is a personal project. Replies come on a best-effort basis.

## Scope

In scope:

- Typed keys that polishkeys stores, logs in a release build, or sends anywhere.
- Keys other than the trigger combos that polishkeys changes or blocks.
- A way for another program to run code with the rights of the elevated autostart task.
- Crashes or hangs of the keyboard hook that block input.

Out of scope:

- Changes to `HKCU\Software\polishkeys` by the local user.
- The UAC prompt when you turn autostart on or off. This is by design.
- Antivirus or SmartScreen warnings for the unsigned exe.
- Attacks that need administrator rights on the computer.
