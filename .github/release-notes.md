It's now easier to check a transcript by ear.

- **Change the speed:** listen at 0.75× to 2×. Voices keep their normal pitch, and Saymoth remembers the speed you chose.
- **Go back 5 seconds:** press ← to hear something again, or → to skip ahead. There's a back button in the player too.
- **Hear a line again:** press R to replay the line you're on from its start.
- **Listen while you fix a line:** press ⌘ Enter (Ctrl Enter on Windows and Linux) to hear the line you're editing without leaving it.

Space still plays and pauses, and − and + change the speed.

The estimates shown before you start use provider prices checked on 31 December 2026.

This version has been tried on a Mac. On Windows and Linux it passes automatic tests but hasn't been tried on a real computer, so please [report any problems](https://github.com/harshrastogii/saymoth/issues).

## Install

**macOS** (Homebrew)

```bash
brew install --cask harshrastogii/tap/saymoth
```

**macOS or Linux** (install script)

```bash
curl -fsSL https://raw.githubusercontent.com/harshrastogii/saymoth/main/install.sh | sh
```

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/harshrastogii/saymoth/main/install.ps1 | iex
```

Or download a file below: `.dmg` for macOS (`aarch64` = Apple Silicon, `x64` = Intel), `-setup.exe` for Windows, `.AppImage`, `.deb` or `.rpm` for Linux.

Saymoth checks for updates by itself and offers to install them.

Saymoth isn't signed by Apple or Microsoft yet. On macOS, if it says it can't check the app, open System Settings → Privacy & Security and click Open Anyway. On Windows, if SmartScreen appears, click More info → Run anyway.

Saymoth includes an unmodified, audio-only build of [FFmpeg](https://ffmpeg.org) (LGPL 2.1 or later). Its source code is attached below.
