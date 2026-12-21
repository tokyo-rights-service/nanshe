# nanshe 0.1.0-preview.2

Save an aggregation once and reuse it on the next file. This Windows preview adds a column-by-column setup screen, persistent patterns and more ways to open delimited text.

[Website](https://nanshe.rights.tokyo/) · [User guide](https://github.com/tokyo-rights-service/nanshe/wiki) · [Sample CSV](https://github.com/tokyo-rights-service/nanshe/blob/v0.1.0-preview.2/examples/orders.csv)

## What changed

- Open CSV, TSV and TXT from the standard picker. Choose **File → Open from all files** for other suffixes or no extension. Folders show all regular files and keep the active table open if a selection is unsupported.
- In **Columns**, inspect the first few values beside each column name or number. Choose a key or one or more metrics per column. Select **Add row count** for a group count.
- Choose **Register pattern** to keep your settings across restarts. Matching files with unique headers can have their columns in a different order. For headerless input, check the column positions before running. [How matching works](https://github.com/tokyo-rights-service/nanshe/wiki/Patterns)
- Compare Before and After in **Split**. Drag the divider to resize the panes. Row counts and byte sizes now use thousands separators.

![Column settings for the sample orders](https://raw.githubusercontent.com/tokyo-rights-service/nanshe/v0.1.0-preview.2/site/columns-en.png)

## Install or update

Close nanshe and choose the x64 installer for Intel and AMD PCs or ARM64 for Windows on Arm. Compare the download with SHA256SUMS. Both installers are unsigned and have not been tested on physical Windows systems. Keep operating system protections enabled. Try copies of non-sensitive data. Installation is per user and updates are manual. No Mac installer is included in this preview.

## Try it

Choose **File → Try sample data**. The example combines 108 orders into nine rows and reduces 2,804 bytes to 215. Return to **Columns**, clear the product key and aggregate again for one row per store. Save this layout as a pattern and reopen the sample CSV through **File → Open files** to see it applied.

The preview shows up to 200 records per table. Aggregation and export include all rows. A summary discards detail and can grow with many keys. Keep the original file.
