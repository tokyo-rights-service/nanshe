# nanshe

Turn many CSV or TSV rows into a smaller summary. Choose the columns that identify a group, add calculations and compare the size of the result with the original. Save the full summary as a new UTF-8 file. All processing runs on your computer.

[Website](https://nanshe.rights.tokyo/) · [Downloads](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.1) · [Wiki](https://github.com/tokyo-rights-service/nanshe/wiki) · [User guide](wiki/Home.md) · [Build and test](wiki/Build-and-test.md) · [Example CSV](examples/orders.csv) · [Packaging](packaging/README.md)

![nanshe grouping 108 orders by store and product](site/summary-en.png)

## Try the example

1. Choose **Try sample data** on the start screen or under **File**. The app opens a working copy of the bundled example with two keys and three metrics.
2. Compare the 108 source records with the nine store and product combinations. Store `01` sold 99 bagels for 297 across 12 orders. The sample shrinks from 2,804 to 215 bytes, including column names.
3. Clear **product** and select **Aggregate**. Each of the three stores now has one row. Clear **store** as well to get a grand total.
4. Choose CSV or TSV under **Output**. After changing settings, aggregate again. Choose **Save new file** and enter an unused name.

This is a summary. You cannot recover the original records from it. Keep the source file. With many groups, long text joins or more output columns, the result can grow.

## Installation and languages

**[0.1.0-preview.1](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.1)** is the first Windows preview. Both installers are unsigned. Keep operating system protections enabled and test with copies of non-sensitive files. See [Installation](wiki/Installation.md) for the package status and removal steps.

| Target | Package | Verification |
| --- | --- | --- |
| Windows on Intel or AMD | [x64 setup](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.1/nanshe-0.1.0-preview.1-windows-x64-setup.exe) | Cross-built, unsigned |
| Windows on Arm | [ARM64 setup](https://github.com/tokyo-rights-service/nanshe/releases/download/v0.1.0-preview.1/nanshe-0.1.0-preview.1-windows-arm64-setup.exe) | Cross-built, unsigned |
| Mac with Apple silicon | ARM64 DMG script | Requires macOS validation |

The app follows your system language. Open the settings gear. Select **English**, **日本語**, **简体中文** or **한국어** under **Language**. Changes apply immediately to all tabs and persist across restarts. Select **System default** to follow the OS again. Other languages fall back to English.

## Use your own data

Drag a folder or press **Ctrl+Shift+O** to browse CSV and TSV files. Drag the right edge of **Folders** to resize it. **Ctrl+B** toggles the folder view. **Ctrl+Shift+B** toggles aggregation settings independently. Press **F10** for menus or **Ctrl+Shift+P** to search commands in any supported language. See [Folders and shortcuts](wiki/Folders-and-shortcuts.md).

Drop multiple files or use **Ctrl+O** to open them in separate tabs. On macOS use Command instead of Ctrl. Check the delimiter, encoding and header row. Select group keys in output order. Keys keep leading zeros. You can aggregate one column in multiple ways and give each output a unique name.

| Task | Guide |
| --- | --- |
| Import CSV, TSV, Shift_JIS, GBK or EUC-KR | [Opening files](wiki/Opening-files.md) |
| Group, deduplicate or get one total | [Grouping](wiki/Grouping.md) |
| Choose among 24 operations and check rounding | [Metrics](wiki/Metrics.md) |
| Inspect the result and write all rows | [Saving results](wiki/Saving-results.md) |
| Diagnose a larger result or a data error | [FAQ](wiki/FAQ.md) |

## Build from source

Install stable Rust with edition 2024 support and your platform's native build tools. On Windows use an MSVC developer shell with the Windows SDK resource compiler. On macOS install Xcode Command Line Tools. The source archive includes the brand sheet used by the build script.

```sh
cargo test --locked
cargo run --locked --release -- examples/orders.csv
```

For the preconfigured sample, run without a path and choose **Try sample data**. For the optional synthetic million-row check, run `cargo test --locked million_rows -- --ignored --nocapture`.

## Current limits

The preview shows up to 200 records per table. Aggregation reads the entire input and keeps per-group state in memory. Percentiles, distinct values and joins can require substantial memory. The complete result occupies local temporary space until discarded. Each tab holds an independent result. Language, appearance and folder width persist across sessions.

## License

The source and documentation are available under the [MIT license](LICENSE). [Brand artwork](ARTWORK.md) is excluded. Portions of the locale, font, icon, menu, folder and packaging code come from the MIT-licensed [seere](https://github.com/tokyo-rights-service/seere) project. Third-party dependencies retain their own licenses.
