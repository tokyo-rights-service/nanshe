# Installation

Choose the download for your computer. Both previews require manual updates.

| Computer | Download |
| --- | --- |
| Windows on an Intel or AMD processor | [x64](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.3/nanshe-0.1.0-preview.3-windows-x64-setup.exe) |
| Windows on an Arm processor | [ARM64](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.3/nanshe-0.1.0-preview.3-windows-arm64-setup.exe) |
| Mac with Apple silicon | [DMG](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.4/nanshe-0.1.0-preview.3-macos-arm64.dmg) · [SHA-256](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.4/nanshe-0.1.0-preview.3-macos-arm64.dmg.sha256) |

## Windows

The [Windows preview](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.3) installers are unsigned and have not been tested on Windows hardware.

Before running setup, compare the installer with its matching SHA-256 file. For example, run `Get-FileHash .\nanshe-0.1.0-preview.3-windows-x64-setup.exe` in PowerShell. A checksum detects changes to a file. It does not establish the publisher's identity. Leave operating system protections enabled.

Setup installs for the current account under `%LOCALAPPDATA%\Programs\nanshe` and adds a Start menu shortcut. Close the app before upgrading or uninstalling. Remove it through Installed apps in Windows Settings.

## Mac

The [Mac preview](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.4) requires **Apple silicon**. Intel Macs are unsupported. Tokyo Rights Service KK. signed the app and disk image with its Developer ID, and Apple notarized the release.

The GitHub release tag is `v0.1.0-preview.4`. The app and download filenames show `0.1.0-preview.3` because the Mac release packages the same app version as the Windows preview.

1. Download the DMG from the table above.
2. To verify the download, save the matching SHA-256 file in the same folder. If both files are in Downloads, run the following commands in Terminal. Continue only if the result ends in `OK`.

   ```sh
   cd ~/Downloads
   shasum -a 256 -c nanshe-0.1.0-preview.3-macos-arm64.dmg.sha256
   ```

3. Open the DMG and drag **nanshe** to **Applications**.
4. Eject the disk image, then open **nanshe** from **Applications**.

To update, save your results, quit nanshe and replace the copy in Applications with the new version. To uninstall, quit nanshe and move the app from Applications to the Trash. Saved patterns and preferences are stored separately.

## Display language

Open the gear at the top right and choose **Settings → Language**. The new language applies to all tabs immediately. Available languages are English, Japanese, Simplified Chinese and Korean. Unsupported system languages use English. Choose **System default** to clear the override.

Your preference is stored in `%APPDATA%\nanshe\language` on Windows and `~/Library/Application Support/nanshe/language` on Mac by default. Removing the preference file restores automatic selection. The theme and folder width are stored alongside it. Registered [patterns](Patterns.md) are stored alongside these preferences. Open tabs, input paths and unsaved plans are session-only.
