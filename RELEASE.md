# nanshe 0.1.0-preview.1

First Windows preview. Group CSV and TSV records by multiple columns, combine 24 operations and save a smaller summary. Check the row count and actual bytes before writing the new file. Keep your original data. A summary discards detail and can grow if you select too many keys.

[Website](https://nanshe.rights.tokyo/) · [User guide](https://github.com/tokyo-rights-service/nanshe/blob/v0.1.0-preview.1/wiki/Home.md) · [Sample CSV](https://github.com/tokyo-rights-service/nanshe/blob/v0.1.0-preview.1/examples/orders.csv)

## Getting started

Choose the x64 installer for Intel and AMD PCs or ARM64 for Windows on Arm. Compare the download with SHA256SUMS. Both packages are unsigned, use per-user installation and have not been tested on physical Windows systems. Keep operating system protections enabled. Use copies of non-sensitive data for testing. Updates are manual. The Apple silicon disk image is pending macOS testing.

Start with **File → Try sample data**. The example combines 108 orders into nine rows. Check that the preview shows 2,804 bytes becoming 215 bytes. Clear the product key and aggregate again to see one row per store.

## Desktop controls

- Drop a folder or press Ctrl+Shift+O. Drag the folder view's right edge to change its width. Ctrl+B hides or restores the view.
- Use Ctrl+F to find a key column. Ctrl+Shift+B toggles the aggregation panel.
- Use F10 to open menus or Ctrl+Shift+P to search commands in English, Japanese, Simplified Chinese and Korean. Open the gear to choose the language and light or dark appearance.
- Press Ctrl+Enter to aggregate and Ctrl+S to save. Existing paths cannot be overwritten.

## Known limits

The preview shows the first 200 records in each table. Aggregation and export process all records. Memory usage depends on group count and operation. The result occupies local temporary storage. Folder filtering applies to expanded directories. Open folders and tables are not restored after restart.
