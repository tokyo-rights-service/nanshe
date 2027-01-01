import AppKit
import SwiftUI
import UniformTypeIdentifiers

@MainActor @_cdecl("nanshe_run")
func runNanshe() {
    let app = NSApplication.shared
    app.delegate = Desktop.shared
    #if DEBUG
        if CommandLine.arguments.dropFirst() == ["--nanshe-ui-test"] {
            do { try smokeTest(Desktop.shared) } catch { fatalError(String(describing: error)) }
            return
        }
    #endif
    app.setActivationPolicy(.regular)
    app.run()
}

@MainActor
final class Desktop: NSObject, NSApplicationDelegate, ObservableObject {
    static let shared = Desktop()
    @Published var catalog: Catalog
    var sidebarWidth: CGFloat?
    var windows = [Workspace]()
    let folders = Folders()
    private var queued = [URL]()
    private var ready = false
    private var quitting = false
    var active: Workspace? { NSApp.mainWindow?.windowController as? Workspace ?? windows.last }

    override init() {
        do { catalog = try Core.call("catalog") } catch { fatalError(String(describing: error)) }
        super.init()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        configure()
        var args = CommandLine.arguments.dropFirst().makeIterator()
        while let arg = args.next() {
            if arg.hasPrefix("-NS") || arg.hasPrefix("-Apple") {
                _ = args.next()
                continue
            }
            if !arg.hasPrefix("-") { queued.append(URL(fileURLWithPath: arg)) }
        }
        ready = true
        open(queued)
        queued.removeAll()
        if windows.isEmpty { add(nil) }
        NSApp.activate(ignoringOtherApps: true)
        if !catalog.warning.isEmpty { report(Failure(failure: catalog.warning)) }
    }
    func application(_ application: NSApplication, open urls: [URL]) {
        if ready { open(urls) } else { queued += urls }
    }
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        if windows.isEmpty { add(nil) }
        return true
    }
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        if windows.contains(where: { $0.doc?.busy == true }) {
            quitting = true
            for w in windows where w.enabled("Stop") { w.execute("Stop") }
            return .terminateLater
        }
        for w in windows { w.releaseDocument() }
        return .terminateNow
    }
    func jobFinished() {
        guard quitting, !windows.contains(where: { $0.doc?.busy == true }) else { return }
        quitting = false
        for w in windows { w.releaseDocument() }
        NSApp.reply(toApplicationShouldTerminate: true)
    }
    func configure() {
        NSApp.appearance = NSAppearance(named: catalog.dark ? .darkAqua : .aqua)
        installMenu()
        for w in windows { w.configureToolbar() }
    }
    func update(_ action: String, _ fields: Fields, id: Int = 0) throws {
        catalog = try Core.call(action, fields, id: id)
        if action == "theme" || action == "language" {
            configure()
        } else {
            for w in windows where w.doc != nil { try w.refresh() }
        }
    }
    func report(_ error: Error) {
        #if DEBUG
            if CommandLine.arguments.contains("--nanshe-ui-test") { fatalError(error.localizedDescription) }
        #endif
        let alert = NSAlert()
        alert.messageText = "nanshe"
        alert.informativeText = error.localizedDescription
        alert.runModal()
    }
    func choose(_ command: String) {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = command == "Folder"
        panel.canChooseFiles = command != "Folder"
        panel.allowsMultipleSelection = true
        if command == "Open" {
            panel.allowedContentTypes = ["csv", "tsv", "txt"].compactMap { UTType(filenameExtension: $0) }
        }
        if panel.runModal() == .OK { open(panel.urls) }
    }
    func open(_ urls: [URL], fromFolder: Bool = false) {
        for url in urls where url.isFileURL {
            let path = fromFolder ? url.path : url.canonicalPath
            if !fromFolder && (try? url.resourceValues(forKeys: [.isDirectoryKey]))?.isDirectory == true {
                if windows.isEmpty { add(nil) }
                folders.add(path)
                active?.showSidebar(true)
            } else if let w = windows.first(where: { $0.doc?.path == path }) {
                w.window?.makeKeyAndOrderFront(nil)
            } else {
                do {
                    let doc: Document = try Core.call("open", ["path": path, "folder": fromFolder])
                    add(doc)
                } catch { report(error) }
            }
        }
    }
    @discardableResult
    func add(_ doc: Document?, separate: Bool = false) -> Workspace {
        let previous = separate ? nil : active
        if let previous, previous.doc == nil, let doc {
            previous.load(doc)
            return previous
        }
        let w = Workspace()
        windows.append(w)
        w.build()
        if let doc { w.load(doc) }
        if let previous, let parent = previous.window, let child = w.window {
            parent.addTabbedWindow(child, ordered: .above)
            w.showSidebar(previous.sidebarVisible)
        }
        w.window?.makeKeyAndOrderFront(nil)
        return w
    }
}

enum Sheet: Identifiable {
    case settings, patterns, register, palette
    case metrics(Int, Bool)
    case rows
    var id: String { String(describing: self) }
}

@MainActor
final class Workspace: NSWindowController, NSWindowDelegate, ObservableObject {
    @Published var doc: Document?
    @Published var source: Preview?
    @Published var result: Preview?
    @Published var view = "Columns" { didSet { updateToolbar() } }
    @Published var progress = 0
    @Published var query = ""
    @Published var focusSearch = false
    @Published var sheet: Sheet?
    var pendingCommand: String?
    func didDismiss() {
        if let id = pendingCommand {
            pendingCommand = nil
            execute(id)
        }
    }
    let split = NSSplitViewController()
    var sidebarVisible: Bool { split.splitViewItems.first?.isCollapsed == false }
    var timer: Timer?
    let selectorControl = NSSegmentedControl()
    var desktop: Desktop { Desktop.shared }
    var catalog: Catalog { desktop.catalog }

    init() {
        let win = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 1220, height: 760),
            styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        super.init(window: win)
        win.isReleasedWhenClosed = false
        win.delegate = self
        win.title = "nanshe"
        win.tabbingIdentifier = "nanshe"
        win.tabbingMode = .automatic
        win.center()
        if !CommandLine.arguments.contains("--nanshe-ui-test") { win.setFrameAutosaveName("nanshe-workspace") }
    }
    required init?(coder: NSCoder) { fatalError() }
    func build() {
        guard let win = window else { return }
        let sidebarHost = NSHostingController(rootView: Sidebar(w: self, app: desktop, folders: desktop.folders))
        sidebarHost.sizingOptions = []
        let side = NSSplitViewItem(sidebarWithViewController: sidebarHost)
        side.minimumThickness = 168
        side.maximumThickness = 416
        side.canCollapse = true
        split.addSplitViewItem(side)
        let contentHost = NSHostingController(rootView: Content(w: self, app: desktop))
        contentHost.sizingOptions = []
        let content = NSSplitViewItem(viewController: contentHost)
        content.minimumThickness = 605
        split.addSplitViewItem(content)
        let size = win.frame
        win.contentViewController = split
        win.setFrame(size, display: false)
        win.minSize = NSSize(width: 840, height: 560)
        split.view.layoutSubtreeIfNeeded()
        split.splitView.setPosition(desktop.sidebarWidth ?? catalog.width ?? 232, ofDividerAt: 0)
        NotificationCenter.default.addObserver(
            self, selector: #selector(resized),
            name: NSSplitView.didResizeSubviewsNotification, object: split.splitView)
        configureToolbar()
    }
    @objc private func resized() {
        guard sidebarVisible, window?.isKeyWindow == true else { return }
        NSObject.cancelPreviousPerformRequests(withTarget: self, selector: #selector(saveWidth), object: nil)
        perform(#selector(saveWidth), with: nil, afterDelay: 0.25)
    }
    @objc private func saveWidth() {
        if sidebarVisible, let width = split.splitView.arrangedSubviews.first?.frame.width,
            (168...416).contains(width)
        {
            desktop.sidebarWidth = width
            try? Core.send("width", ["width": width])
        }
    }
    func showSidebar(_ visible: Bool) { split.splitViewItems.first?.isCollapsed = !visible }
    func windowShouldClose(_ sender: NSWindow) -> Bool { doc?.busy != true }
    func releaseDocument() {
        timer?.invalidate()
        if let d = doc { try? Core.send("close", id: d.id) }
    }
    func windowWillClose(_ notification: Notification) {
        NotificationCenter.default.removeObserver(self)
        NSObject.cancelPreviousPerformRequests(withTarget: self)
        releaseDocument()
        desktop.windows.removeAll { $0 === self }
        window?.contentViewController = nil
        for item in split.splitViewItems { split.removeSplitViewItem(item) }
    }
    func load(_ document: Document) {
        window?.title = document.name
        window?.representedURL = document.path.map { URL(fileURLWithPath: $0) }
        do { try accept(document, reload: true) } catch { desktop.report(error) }
    }
    func accept(_ next: Document, reload: Bool = false) throws {
        let wasRunning = doc?.busy == true && doc?.saving == false
        if reload {
            source = next.sourceBytes == nil ? nil : try Core.call("preview", ["output": false], id: next.id)
            query = ""
        }
        if next.report == nil {
            result = nil
            if reload || view != "Input" || next.busy { view = "Columns" }
        } else if reload || result == nil {
            result = try Core.call("preview", ["output": true], id: next.id)
            if wasRunning || reload { view = "Split" }
        }
        doc = next
        updateToolbar()
        if next.busy && timer == nil {
            progress = 0
            timer = Timer.scheduledTimer(
                timeInterval: 0.08, target: self, selector: #selector(tick), userInfo: nil, repeats: true)
        }
    }
    @objc func tick() {
        guard let d = doc else { return }
        do {
            let reply: ProgressReply = try Core.call("poll", id: d.id)
            if let rows = reply.rows {
                progress = rows
                return
            }
            timer?.invalidate()
            timer = nil
            try refresh()
            desktop.jobFinished()
        } catch {
            timer?.invalidate()
            timer = nil
            desktop.report(error)
        }
    }
    func refresh() throws {
        guard let d = doc else { return }
        try accept(Core.call("state", id: d.id))
    }
    func change(_ action: String, _ args: Fields = [:]) {
        guard let d = doc else { return }
        do {
            try accept(Core.call(action, args, id: d.id), reload: action == "reload")
            if ["undo", "redo", "metrics", "apply"].contains(action) { view = "Columns" }
        } catch { desktop.report(error) }
    }
    func reload(format: String? = nil, header: Bool? = nil, encoding: String? = nil) {
        guard let d = doc else { return }
        change(
            "reload",
            ["format": format ?? d.format, "header": header ?? d.header, "encoding": encoding ?? d.encoding])
    }
    func editMetrics(_ col: Int) {
        guard let d = doc, d.valid, !d.plan.keys.contains(col) else { return }
        do { sheet = .metrics(col, try Core.call("numeric", ["col": col], id: d.id)) } catch {
            desktop.report(error)
        }
    }
    func save() {
        guard let d = doc, d.report != nil, !d.busy else { return }
        let panel = NSSavePanel()
        panel.directoryURL = d.path.map { URL(fileURLWithPath: $0).deletingLastPathComponent() }
        let name = URL(fileURLWithPath: d.path ?? "orders.csv").deletingPathExtension().lastPathComponent
        panel.nameFieldStringValue = name + "_summary." + d.plan.output
        panel.message = catalog.l(
            "未使用のファイル名を指定してください。", "Choose an unused file name.", "请选择未使用的文件名。", "사용하지 않은 파일 이름을 지정하세요.")
        if panel.runModal() == .OK, let url = panel.url { change("save", ["path": url.path]) }
    }
}

// Foundation sometimes shortens /private/var to /var, a symlink. Resolve a
// user-selected root once. The Rust tree rejects links below it on every scan.
extension URL {
    var canonicalPath: String {
        guard let resolved = realpath(path, nil) else { return path }
        defer { free(resolved) }
        return String(cString: resolved)
    }
}
