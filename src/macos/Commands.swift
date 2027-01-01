import AppKit

let views = ["Columns", "Input", "Split", "Output"]
let symbols = [
    "Open": "folder", "Folder": "folder.badge.plus", "Folders": "sidebar.left", "Reload": "arrow.clockwise",
    "Find": "magnifyingglass", "Undo": "arrow.uturn.backward", "Redo": "arrow.uturn.forward",
    "Columns": "slider.horizontal.3", "Input": "tablecells", "Split": "rectangle.split.1x2",
    "Output": "tablecells.fill",
    "Palette": "command", "Settings": "gearshape", "Run": "sum", "Save": "square.and.arrow.down",
    "Stop": "stop.circle", "Register": "bookmark", "PatternsList": "bookmark.fill", "Sample": "doc.badge.gearshape",
]

struct Shortcut {
    let key: String
    var modifiers: NSEvent.ModifierFlags = [.command]
    init(_ key: String, _ modifiers: NSEvent.ModifierFlags = [.command]) {
        self.key = key
        self.modifiers = modifiers
    }
    var searchName: String {
        hint.replacingOccurrences(of: "⌘", with: "Cmd+").replacingOccurrences(of: "⇧", with: "Shift+")
            .replacingOccurrences(of: "⌥", with: "Option+").replacingOccurrences(of: "⌃", with: "Ctrl+")
            .replacingOccurrences(of: "↩", with: "Enter").replacingOccurrences(of: "⇥", with: "Tab")
            .replacingOccurrences(of: "Shift+Cmd+", with: "Cmd+Shift+")
            .replacingOccurrences(of: "Option+Cmd+", with: "Cmd+Option+")
    }
    var hint: String {
        let glyph = ["\r": "↩", "\t": "⇥"][key] ?? key.uppercased()
        return (modifiers.contains(.control) ? "⌃" : "") + (modifiers.contains(.option) ? "⌥" : "")
            + (modifiers.contains(.shift) ? "⇧" : "") + (modifiers.contains(.command) ? "⌘" : "") + glyph
    }
}
let shortcuts: [String: Shortcut] = [
    "Open": Shortcut("o"), "Folder": Shortcut("o", [.command, .shift]), "Save": Shortcut("s"),
    "Close": Shortcut("w"), "Reload": Shortcut("r"), "Undo": Shortcut("z"),
    "Redo": Shortcut("z", [.command, .shift]),
    "Find": Shortcut("f"), "Duplicate": Shortcut("d", [.command, .shift]), "Folders": Shortcut("b"),
    "Columns": Shortcut("b", [.command, .shift]), "Input": Shortcut("1", [.command, .option]),
    "Split": Shortcut("2", [.command, .option]), "Output": Shortcut("3", [.command, .option]),
    "Palette": Shortcut("p", [.command, .shift]), "Settings": Shortcut(","), "Run": Shortcut("\r"),
    "Previous": Shortcut("\t", [.control, .shift]), "Next": Shortcut("\t", [.control]),
]

extension Desktop: NSMenuItemValidation {
    func installMenu() {
        let main = NSMenu()
        let c = catalog
        func menu(_ name: String) -> NSMenu {
            let item = main.addItem(withTitle: name, action: nil, keyEquivalent: "")
            let sub = NSMenu(title: name)
            item.submenu = sub
            return sub
        }
        func add(_ id: String, to menu: NSMenu) {
            let key = shortcuts[id]
            let item = menu.addItem(
                withTitle: c.title(id), action: #selector(performCommand(_:)), keyEquivalent: key?.key ?? "")
            item.representedObject = id
            item.target = self
            item.keyEquivalentModifierMask = key?.modifiers ?? []
        }
        let app = menu("nanshe")
        add("About", to: app)
        add("Settings", to: app)
        app.addItem(.separator())
        app.addItem(
            withTitle: c.l("nanshe を隠す", "Hide nanshe", "隐藏 nanshe", "nanshe 가리기"),
            action: #selector(NSApplication.hide(_:)), keyEquivalent: "h")
        app.addItem(
            withTitle: c.l("nanshe を終了", "Quit nanshe", "退出 nanshe", "nanshe 종료"),
            action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        for (i, group) in c.groups.enumerated() {
            let sub = menu(c.heads[i])
            for cmd in group where !["About", "Settings"].contains(cmd.id) {
                if i == 5 && ["Duplicate", "Close"].contains(cmd.id) { continue }
                add(cmd.id, to: sub)
            }
            if i == 1 {
                sub.addItem(.separator())
                for (label, action, key) in [
                    (c.l("カット", "Cut", "剪切", "오려두기"), "cut:", "x"), (c.l("コピー", "Copy", "复制", "복사"), "copy:", "c"),
                    (c.l("ペースト", "Paste", "粘贴", "붙여넣기"), "paste:", "v"),
                    (c.l("すべて選択", "Select All", "全选", "모두 선택"), "selectAll:", "a"),
                ] {
                    sub.addItem(withTitle: label, action: NSSelectorFromString(action), keyEquivalent: key)
                }
            }
            if i == 5 {
                sub.addItem(.separator())
                sub.addItem(
                    withTitle: c.l("新規ウィンドウ", "New Window", "新建窗口", "새 윈도우"), action: #selector(newWindow),
                    keyEquivalent: "n"
                ).target = self
                sub.addItem(
                    withTitle: c.l("最小化", "Minimize", "最小化", "최소화"),
                    action: #selector(NSWindow.performMiniaturize(_:)), keyEquivalent: "m")
                sub.addItem(
                    withTitle: c.l("タブを別のウィンドウに移動", "Move Tab to New Window", "将标签页移到新窗口", "탭을 새 윈도우로 이동"),
                    action: #selector(NSWindow.moveTabToNewWindow(_:)), keyEquivalent: "")
                NSApp.windowsMenu = sub
            }
        }
        NSApp.mainMenu = main
    }
    @objc func newWindow() { add(nil, separate: true) }
    private var field: NSTextView? { NSApp.keyWindow?.firstResponder as? NSTextView }
    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let id = item.representedObject as? String else { return true }
        if let field, id == "Undo" || id == "Redo" {
            return (id == "Undo" ? field.undoManager?.canUndo : field.undoManager?.canRedo) == true
        }
        if active?.sheet != nil { return false }
        item.state =
            (views.contains(id) && active?.doc != nil && active?.view == id)
                || (id == "Folders" && active?.sidebarVisible == true) ? .on : .off
        return active?.enabled(id) ?? ["Open", "OpenAny", "Folder", "Settings", "Sample", "About"].contains(id)
    }
    @objc func performCommand(_ item: NSMenuItem) {
        guard let id = item.representedObject as? String else { return }
        if let field, id == "Undo" || id == "Redo" {
            if id == "Undo" { field.undoManager?.undo() } else { field.undoManager?.redo() }
            return
        }
        if active == nil { add(nil) }
        active?.execute(id)
    }
}

extension Workspace: NSToolbarDelegate {
    func enabled(_ id: String) -> Bool {
        let valid = doc?.valid == true
        switch id {
        case "Open", "OpenAny", "Folder", "Folders", "Sample", "Settings", "About", "Palette", "PatternsList":
            return true
        case "Close": return doc?.busy != true
        case "Next", "Previous": return (window?.tabbedWindows?.count ?? 0) > 1
        case "Reload": return doc?.busy == false
        case "Columns": return doc != nil
        case "Reveal": return doc?.path != nil
        case "Input": return source != nil
        case "Split", "Output": return result != nil
        case "Save": return valid && result != nil
        case "Run", "Register": return valid && doc?.plan.empty == false
        case "Stop": return doc?.busy == true && doc?.saving == false
        case "ClearKeys": return valid && doc?.plan.keys.isEmpty == false
        case "ClearFind": return !query.isEmpty
        case "Add": return valid && (doc?.plan.keys.count ?? 0) < (source?.headers.count ?? 0)
        case "Undo": return valid && doc?.undo == true
        case "Redo": return valid && doc?.redo == true
        case "Find", "AllKeys", "Duplicate": return valid
        default: return false
        }
    }
    func execute(_ id: String) {
        guard enabled(id) else { return }
        do {
            switch id {
            case "Open", "OpenAny", "Folder": desktop.choose(id)
            case "Sample": desktop.add(try Core.call("sample") as Document)
            case "Folders": showSidebar(!sidebarVisible)
            case "Reveal":
                if let path = doc?.path {
                    showSidebar(true)
                    desktop.folders.reveal(path)
                }
            case "Reload": reload()
            case "Run": change("run")
            case "Stop": change("stop")
            case "Save": save()
            case "Undo", "Redo": change(id.lowercased())
            case "Columns", "Input", "Split", "Output": view = id
            case "AllKeys", "ClearKeys":
                view = "Columns"
                change(id == "AllKeys" ? "allKeys" : "clearKeys")
            case "Add":
                if let col = source?.headers.indices.first(where: { doc?.plan.keys.contains($0) == false }) {
                    view = "Columns"
                    editMetrics(col)
                }
            case "Find":
                view = "Columns"
                focusSearch = true
            case "ClearFind": query = ""
            case "Next": window?.selectNextTab(nil)
            case "Previous": window?.selectPreviousTab(nil)
            case "Duplicate":
                if let d = doc {
                    let copy: Document = try Core.call("duplicate", id: d.id)
                    let w = desktop.add(copy)
                    w.view = view
                }
            case "Close": window?.performClose(nil)
            case "Settings": sheet = .settings
            case "Register": sheet = .register
            case "PatternsList": sheet = .patterns
            case "Palette": sheet = .palette
            case "About":
                NSApp.orderFrontStandardAboutPanel(options: [
                    .applicationName: "nanshe", .applicationVersion: catalog.version,
                ])
            default: break
            }
        } catch { desktop.report(error) }
    }

    func configureToolbar() {
        let toolbar = NSToolbar(identifier: "nanshe")
        toolbar.displayMode = .iconOnly
        toolbar.delegate = self
        toolbar.allowsUserCustomization = true
        toolbar.autosavesConfiguration = !CommandLine.arguments.contains("--nanshe-ui-test")
        window?.toolbarStyle = .unified
        window?.toolbar = toolbar
        updateToolbar()
    }

    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        [
            .toggleSidebar, .sidebarTrackingSeparator, .init("Open"), .init("Reload"), .flexibleSpace,
            .init("Views"), .flexibleSpace, .init("Run"), .init("Save"), .init("Palette"), .init("Settings"),
        ]
    }
    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        toolbarDefaultItemIdentifiers(toolbar)
            + ["Folder", "Undo", "Redo", "Find", "Register", "PatternsList"].map { NSToolbarItem.Identifier($0) }
    }
    func toolbar(
        _ toolbar: NSToolbar, itemForItemIdentifier identifier: NSToolbarItem.Identifier,
        willBeInsertedIntoToolbar flag: Bool
    ) -> NSToolbarItem? {
        let id = identifier.rawValue
        if identifier == .toggleSidebar || identifier == .sidebarTrackingSeparator || identifier == .flexibleSpace {
            return nil
        }
        let item = NSToolbarItem(itemIdentifier: identifier)
        item.autovalidates = false
        item.target = self
        item.action = #selector(clicked(_:))
        if id == "Views" {
            item.label = catalog.heads[3]
            selectorControl.segmentCount = views.count
            selectorControl.trackingMode = .selectOne
            selectorControl.segmentStyle = .texturedRounded
            selectorControl.target = self
            selectorControl.action = #selector(selectView)
            for (i, v) in views.enumerated() {
                selectorControl.setImage(
                    NSImage(systemSymbolName: symbols[v]!, accessibilityDescription: catalog.title(v)),
                    forSegment: i)
                selectorControl.setToolTip(hint(v), forSegment: i)
                selectorControl.setWidth(36, forSegment: i)
            }
            item.view = selectorControl
        } else {
            label(item, id: id)
        }
        item.paletteLabel = item.label
        return item
    }
    func hint(_ id: String) -> String { catalog.title(id) + (shortcuts[id].map { "   " + $0.hint } ?? "") }
    func label(_ item: NSToolbarItem, id: String) {
        item.label = catalog.title(id)
        item.toolTip = hint(id)
        item.image = NSImage(systemSymbolName: symbols[id] ?? "circle", accessibilityDescription: item.label)
    }
    func updateToolbar() {
        selectorControl.selectedSegment = doc == nil ? -1 : (views.firstIndex(of: view) ?? 0)
        for i in 0..<selectorControl.segmentCount { selectorControl.setEnabled(enabled(views[i]), forSegment: i) }
        for item in window?.toolbar?.items ?? [] {
            let id = item.itemIdentifier.rawValue
            guard symbols[id] != nil else { continue }
            let command = id == "Run" && enabled("Stop") ? "Stop" : id
            if id == "Run" { label(item, id: command) }
            item.isEnabled = enabled(command)
        }
    }
    @objc func selectView() {
        if views.indices.contains(selectorControl.selectedSegment) {
            execute(views[selectorControl.selectedSegment])
        }
    }
    @objc func clicked(_ item: NSToolbarItem) {
        let id = item.itemIdentifier.rawValue
        execute(id == "Run" && enabled("Stop") ? "Stop" : id)
    }
}
