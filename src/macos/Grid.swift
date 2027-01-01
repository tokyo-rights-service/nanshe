import SwiftUI

// AppKit virtualizes the visible cells and provides native column resizing,
// horizontal scrolling and keyboard selection in both panes.
struct GridView: NSViewRepresentable {
    let preview: Preview
    let keys: [Int]
    func makeCoordinator() -> Coordinator { Coordinator(preview) }
    func makeNSView(context: Context) -> NSScrollView {
        let scroll = NSScrollView()
        scroll.hasVerticalScroller = true
        scroll.hasHorizontalScroller = true
        scroll.autohidesScrollers = true
        let table = GridTable()
        table.style = .plain
        table.rowHeight = 25
        table.usesAlternatingRowBackgroundColors = true
        table.gridStyleMask = [.solidVerticalGridLineMask]
        table.columnAutoresizingStyle = .noColumnAutoresizing
        table.allowsColumnReordering = false
        table.allowsMultipleSelection = true
        table.dataSource = context.coordinator
        table.delegate = context.coordinator
        scroll.documentView = table
        return scroll
    }
    func updateNSView(_ scroll: NSScrollView, context: Context) {
        guard let table = scroll.documentView as? GridTable else { return }
        let owner = context.coordinator
        if table.tableColumns.isEmpty || owner.preview.headers != preview.headers || owner.keys != keys {
            for column in table.tableColumns { table.removeTableColumn(column) }
            for i in -1..<preview.headers.count {
                let column = NSTableColumn(identifier: .init(String(i)))
                let name = i < 0 ? "#" : preview.headers[i]
                column.title = (keys.contains(i) ? "◆  " : "") + name
                column.minWidth = 46
                column.width = i < 0 ? 52 : max(126, min(250, CGFloat(name.count) * 8 + 48))
                column.resizingMask = .userResizingMask
                table.addTableColumn(column)
            }
        }
        owner.keys = keys
        owner.preview = preview
        table.reloadData()
    }
    final class Coordinator: NSObject, NSTableViewDataSource, NSTableViewDelegate {
        var preview: Preview
        var keys: [Int] = []
        init(_ preview: Preview) { self.preview = preview }
        func numberOfRows(in tableView: NSTableView) -> Int { preview.rows.count }
        func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
            guard let col = tableColumn.flatMap({ Int($0.identifier.rawValue) }) else { return nil }
            let id = NSUserInterfaceItemIdentifier("value")
            let cell =
                tableView.makeView(withIdentifier: id, owner: self) as? NSTextField
                ?? NSTextField(labelWithString: "")
            let value = col < 0 ? (row + 1).grouped : preview.rows[row][col]
            cell.identifier = id
            cell.lineBreakMode = .byTruncatingTail
            cell.maximumNumberOfLines = 1
            cell.stringValue = String(value.prefix(1024))
            cell.toolTip = String(value.prefix(2048))
            cell.alignment = col < 0 ? .right : .left
            cell.textColor = col < 0 ? .secondaryLabelColor : .labelColor
            cell.font = .monospacedDigitSystemFont(ofSize: 13, weight: keys.contains(col) ? .medium : .regular)
            return cell
        }
    }
}

final class GridTable: NSTableView {
    @objc func copy(_ sender: Any?) {
        guard let owner = dataSource as? GridView.Coordinator, !selectedRowIndexes.isEmpty else { return }
        let text = selectedRowIndexes.map { owner.preview.rows[$0].joined(separator: "\t") }.joined(separator: "\n")
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }
}
