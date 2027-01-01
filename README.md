# nanshe

Summarize comma- or tab-separated files, including TXT exports. Choose the columns that identify a group, add calculations and compare the size of the result with the original. Save the full summary as a new UTF-8 file. All processing runs on your computer.

[Website](https://nanshe.rights.tokyo/) · [Downloads](https://github.com/tokyo-rights-service/nanshe/releases) · [Wiki](https://github.com/tokyo-rights-service/nanshe/wiki) · [User guide](wiki/Home.md) · [Build and test](wiki/Build-and-test.md) · [Example CSV](examples/orders.csv) · [Packaging](packaging/README.md)

## Download and install

Choose the preview for your computer. Updates are manual on both platforms.

| Computer | Download | Verification |
| --- | --- | --- |
| Mac with Apple silicon | [DMG](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.6/nanshe-0.1.0-preview.6-macos-arm64.dmg) · [SHA-256](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.6/nanshe-0.1.0-preview.6-macos-arm64.dmg.sha256) | Signed with Developer ID and notarized by Apple |
| Windows on Intel or AMD | [x64 setup](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.6/nanshe-0.1.0-preview.6-windows-x64-setup.exe) | Cross-built, unsigned |
| Windows on Arm | [ARM64 setup](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.6/nanshe-0.1.0-preview.6-windows-arm64-setup.exe) | Cross-built, unsigned |

**Mac with Apple silicon** — Open the DMG, drag **nanshe** to **Applications**, eject the disk image and launch nanshe from **Applications**. The [Mac release](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.6) (`0.1.0-preview.6`) uses native macOS windows and tabs. It requires macOS 13 or later on Apple silicon.

**Windows** — Choose x64 for Intel or AMD PCs and ARM64 for Windows on Arm. Both [Windows preview](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.6) installers are unsigned and have not been tested on Windows hardware. Keep system protections enabled and try copies of non-sensitive files.

See [Installation](wiki/Installation.md) for checksum verification, updates and removal.

## Try the example

![nanshe grouping 108 orders by store and product](site/summary-en.png)

1. Choose **Try sample data** on the start screen or under **File**. The app opens a working copy of the bundled example with two keys and three metrics.
2. Compare the 108 source records with the nine store and product combinations. Store `01` sold 99 bagels for 297 across 12 orders. The sample shrinks from 2,804 to 215 bytes, including column names.
3. In **Columns**, clear **product** and select **Aggregate**. Each of the three stores now has one row. Clear **store** as well to get a grand total.
4. Choose CSV or TSV under **Output**. After changing settings, aggregate again. Choose **Save new file** and enter an unused name.

This is a summary. You cannot recover the original records from it. Keep the source file. With many groups, long text joins or more output columns, the result can grow.

## Display language

The app follows your system language. Open the settings gear. Select **English**, **日本語**, **简体中文** or **한국어** under **Language**. Changes apply immediately to all tabs and persist across restarts. Select **System default** to follow the OS again. Other languages fall back to English.

## Reuse a column layout

In **Columns**, each row shows a column name and up to three sample values. Choose a group key or one or more metrics for that column. Leave a column unassigned to omit it. With **First row as headers** off, the list uses column numbers such as C1 and C2.

![Columns with store and product selected as keys, units and revenue set to Sum, and Add row count checked](site/columns-en.png)

Choose **Register pattern** to save the keys, metrics, output names and file format on your computer. Open next month’s file after restarting nanshe and the settings can apply automatically. With unique, nonempty headers, the full set of names must match in any order. Headerless files match by column count and position. Check the sample values before running. See [Saved patterns](wiki/Patterns.md) for matching rules and manual alternatives.

Select **Aggregate** to compare the source above the result. Drag the horizontal divider to change the height of each pane. The progress counter, row totals and byte sizes use commas every three digits. This formatting leaves the exported data unchanged.

## Use your own data

**Open files** defaults to CSV, TSV and TXT. Choose **File → Open from all files** for exports with no extension or a different suffix. nanshe checks for tab- or comma-separated text. The folder view shows all regular files. If a file cannot be opened, the current table stays open.

On macOS, use **Command (⌘)** in place of **Ctrl** for the shortcuts below.

Drag a folder or press **Ctrl+Shift+O** to browse all regular files. Drag the right edge of **Folders** to resize it. **Ctrl+B** toggles the folder view. **Ctrl+Shift+B** returns to **Columns**. Press **F10** for menus or **Ctrl+Shift+P** to search commands in any supported language. See [Folders and shortcuts](wiki/Folders-and-shortcuts.md).

Drop multiple files or use **Ctrl+O** to open them in separate tabs. Check the delimiter, encoding and header row. Select group keys in output order. Keys keep leading zeros. You can aggregate one column in multiple ways and give each output a unique name.

| Task | Guide |
| --- | --- |
| Save and automatically reuse the same settings after restarting | [Saved patterns](wiki/Patterns.md) |
| Import CSV, TSV or TXT and select a character encoding | [Opening files](wiki/Opening-files.md) |
| Group, deduplicate or get one total | [Grouping](wiki/Grouping.md) |
| Choose among 24 operations and check rounding | [Metrics](wiki/Metrics.md) |
| Inspect the result and write all rows | [Saving results](wiki/Saving-results.md) |
| Diagnose a larger result or a data error | [FAQ](wiki/FAQ.md) |

## Build from source

Install stable Rust with edition 2024 support and your platform's native build tools. On Windows use an MSVC developer shell with the Windows SDK resource compiler. For the Mac source build, use macOS 13 or later and Xcode Command Line Tools with Swift. The source archive includes the brand sheet used by the build script.

```sh
cargo test --locked
cargo run --locked --release -- examples/orders.csv
```

nanshe uses Rust and egui on Windows and Linux. On macOS, Cargo compiles the Swift AppKit and SwiftUI interface in `src/macos` and links it with the Rust engine. All versions share the same aggregation, import, export and pattern code. The screenshots show the Mac interface.

Drag a preview column boundary to resize it. Select rows and press **Ctrl+C** (**⌘C** on a Mac) to copy them as tab-separated text. Use **Ctrl+1/2/3** on Windows or **⌘⌥1/2/3** on a Mac to switch between source, split and summary. Mac users can open a separate window with **⌘N** or move an existing tab from the Window menu.

For the preconfigured sample, run without a path and choose **Try sample data**. For the optional synthetic million-row check, run `cargo test --locked million_rows -- --ignored --nocapture`.

For macOS packaging, see [Build, sign and notarize the Apple silicon DMG](packaging/README.md#apple-silicon).

## Current limits

The preview shows up to 200 records per table. Aggregation reads the entire input and keeps per-group state in memory. Percentiles, distinct values and joins can require substantial memory. The complete result occupies local temporary space until discarded. Each tab holds an independent result. Language, appearance, folder width and registered patterns persist across sessions.

## License

The source and documentation are available under the [MIT license](LICENSE). [Brand artwork](ARTWORK.md) is excluded. Portions of the locale, font, icon, menu, folder and packaging code come from the MIT-licensed [seere](https://github.com/tokyo-rights-service/seere) project. The Mac build script adapts code from [nisaba](https://github.com/tokyo-rights-service/nisaba) under the MIT license. Third-party dependencies retain their own licenses.
