You can now search everything that was said, in all your transcripts at once.

- **Search on the History page:** type a word or phrase and see every recording where it was said, with the time, the speaker and the words around it.
- **Go straight to the moment:** click a result to open the transcript at that line, ready to play from there. A back button returns you to the results.
- **Finds what you mean:** capitals, accents and punctuation don't matter, so "kaminski" finds "Kamiński". If nobody said the exact phrase, it shows where all the words come up close together.
- **Works from the keyboard:** press ⌘F (Ctrl F on Windows and Linux) on the History page, then use the arrow keys and Enter.

The search box inside a transcript now follows the same rules, so it matches from the start of a word. "art" finds "artist" but not "start".

Searching happens on your computer. Nothing is sent anywhere, and it uses no credit.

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
