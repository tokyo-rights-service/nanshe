# nanshe user guide

Use nanshe when you need one row per store, product, date or other combination of columns. You decide which details to keep. The desktop app works locally and leaves the input file unchanged.

[Website](https://nanshe.rights.tokyo/) · [Mac preview (Apple silicon)](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.5) · [Windows preview](https://github.com/tokyo-rights-service/nanshe/releases/tag/v0.1.0-preview.3) · [Source code](https://github.com/tokyo-rights-service/nanshe)

See [Installation](Installation.md) for downloads, checksum verification and manual updates. The Mac preview is signed with Developer ID and notarized by Apple. The Windows installers are unsigned.

## Your first summary

Choose **File → Try sample data**. The source and result appear together. The two highlighted columns are the group keys. Each output row describes one store and product. The remaining columns contain the sum of units, total revenue and number of orders.

| store | product | units_sum | revenue_sum | rows |
| --- | --- | ---: | ---: | ---: |
| 01 | Bagel | 99 | 297 | 12 |
| 01 | Coffee | 96 | 384 | 12 |
| 01 | Toast | 93 | 465 | 12 |

![Source orders above the summary, with 108 records reduced to nine](../site/summary-en.png)

In **Columns**, clear **product** and aggregate again. Store 01 now occupies one row with 288 units, revenue of 1,146 and 36 orders. Choose **Save new file**. Keep the original if you might need individual orders again.

## Repeat the same summary

Open **Columns** and choose **Register pattern**. Save the store totals as a named pattern, then open another file with the same five column names. The pattern can restore your choices after a restart, even if the columns have moved. Check the samples and choose **Aggregate** to run it. See [Saved patterns](Patterns.md) for headerless files and multiple patterns.

## Learn more

- [Install the app and choose your language](Installation.md)
- [Open files and adjust import settings](Opening-files.md)
- [Browse folders, resize panels and use keyboard shortcuts](Folders-and-shortcuts.md)
- [Group by several columns or remove duplicates](Grouping.md)
- [Register and reuse a pattern](Patterns.md)
- [Compare the 24 operations](Metrics.md)
- [Understand file sizes and save results](Saving-results.md)
- [Troubleshoot errors and performance](FAQ.md)
- [Build and test the app](Build-and-test.md)
