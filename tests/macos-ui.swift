// Debug-only integration test. Rust provides an isolated, short-lived profile.
import AppKit

@MainActor func smokeTest(_ app: Desktop) throws {
    func drain(_ seconds: Double = 0.12) {
        RunLoop.main.run(until: Date(timeIntervalSinceNow: seconds))
    }
    func wait(_ w: Workspace) {
        let deadline = Date(timeIntervalSinceNow: 10)
        while w.doc?.busy == true && Date() < deadline { drain(0.04) }
        precondition(w.doc?.busy == false)
    }
    func check(_ w: Workspace, _ name: String) throws {
        drain()
        let view = w.window!.attachedSheet?.contentView ?? w.window!.contentView!
        view.layoutSubtreeIfNeeded()
        precondition(view.bounds.width > 345 && view.bounds.height > 120)
        if let path = ProcessInfo.processInfo.environment["NANSHE_TEST_IMAGES"],
            let bitmap = NSBitmapImageRep(
                bitmapDataPlanes: nil, pixelsWide: Int(view.bounds.width), pixelsHigh: Int(view.bounds.height),
                bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
                bytesPerRow: 0, bitsPerPixel: 0)
        {
            view.cacheDisplay(in: view.bounds, to: bitmap)
            try bitmap.representation(using: .png, properties: [:])!.write(
                to: URL(fileURLWithPath: path).appendingPathComponent(name + ".png"), options: .withoutOverwriting)
        }
    }
    let dir = FileManager.default.temporaryDirectory.resolvingSymlinksInPath().appendingPathComponent(
        UUID().uuidString)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: false)
    defer { try? FileManager.default.removeItem(at: dir) }
    app.configure()
    try app.update("language", ["code": "ja"])
    precondition(app.catalog.operations.count == 24 && app.catalog.title("Run") == "集計する")
    let w = app.add(nil)
    try check(w, "welcome")
    w.execute("Sample")
    wait(w)
    let d = w.doc!
    precondition(d.report?.rows == 108 && d.report?.groups == 9 && d.report?.bytes == 215)
    precondition(w.view == "Split" && w.source?.rows.count == 108 && w.result?.rows.count == 9)
    precondition(w.selectorControl.selectedSegment == 2 && w.enabled("Save"))
    try check(w, "summary")
    w.execute("Columns")
    try check(w, "columns")
    if ProcessInfo.processInfo.environment["NANSHE_TEST_IMAGES"] != nil {
        w.window?.setContentSize(NSSize(width: 1220, height: 780))
        for code in ["ja", "zh-CN", "ko", "en"] {
            try app.update("language", ["code": code])
            w.execute("Split")
            try check(w, "summary-" + code)
            w.execute("Columns")
            try check(w, "columns-" + code)
        }
        w.execute("Register")
        drain(0.4)
        try check(w, "register-en")
        w.sheet = nil
        drain(0.4)
        w.editMetrics(2)
        drain(0.4)
        try check(w, "metrics-en")
        w.sheet = nil
        drain(0.4)
        try app.update("language", ["code": "ja"])
    }
    w.execute("Folders")
    precondition(!w.sidebarVisible)
    w.execute("Folders")
    precondition(w.sidebarVisible)
    w.editMetrics(2)
    drain(0.35)
    precondition(w.window?.attachedSheet != nil)
    try check(w, "metrics")
    w.sheet = nil
    drain(0.35)
    let metrics = [Metric(col: 2, op: "percentile", alias: "P75", percentile: 75), Metric(col: 2, op: "sum")]
    w.change(
        "metrics", ["col": 2, "metrics": try JSONSerialization.jsonObject(with: JSONEncoder().encode(metrics))])
    precondition(w.doc?.plan.metrics(2) == metrics && w.result == nil)
    w.execute("Undo")
    precondition(w.doc?.plan.metrics(2).first?.op == "sum")
    w.execute("Run")
    wait(w)
    w.execute("Palette")
    drain(0.35)
    precondition(w.window?.attachedSheet != nil)
    try check(w, "palette")
    w.sheet = nil
    drain(0.35)
    try app.update("register", ["name": "店舗別", "auto": true], id: d.id)
    precondition(w.doc?.pattern == 0)
    w.execute("Duplicate")
    let copy = app.windows.last!
    precondition(w !== copy && copy.doc?.id != d.id && w.window?.tabbedWindows?.count == 2)
    copy.change("key", ["col": 1])
    precondition(copy.result == nil && !copy.enabled("Save") && w.result != nil)
    copy.execute("Undo")
    precondition(copy.doc?.plan.keys == [0, 1])
    copy.execute("Redo")
    copy.execute("Run")
    wait(copy)
    precondition(copy.result?.rows.count == 3)
    let out = dir.appendingPathComponent("結果.csv")
    copy.change("save", ["path": out.path])
    wait(copy)
    let bytes = try Data(contentsOf: out)
    copy.change("save", ["path": out.path])
    wait(copy)
    let after = try Data(contentsOf: out)
    precondition(!copy.doc!.error.isEmpty && !bytes.isEmpty && bytes == after)
    copy.change("apply", ["index": 0])
    precondition(copy.doc?.plan.keys == [0, 1])
    try app.update("remove", ["index": 0])
    precondition(app.catalog.patterns.isEmpty && copy.doc?.pattern == nil)
    copy.window?.close()
    drain()
    let inputs: [Entry] = try Core.call(
        "scan", ["tree": ["roots": [dir.canonicalPath], "expanded": [dir.canonicalPath]]])
    precondition(inputs.count == 2, String(describing: inputs))
    app.open([URL(fileURLWithPath: out.canonicalPath)], fromFolder: true)
    let file = app.windows.last!
    precondition(file.source?.rows.count == 3)
    file.reload(format: "csv", header: false, encoding: "UTF-8")
    precondition(file.source?.rows.count == 4)
    file.change("rows", ["alias": "Total"])
    file.change("output", ["format": "tsv"])
    file.execute("Run")
    wait(file)
    precondition(file.result?.headers == ["Total"] && file.result?.rows == [["4"]])
    try app.update("theme", ["dark": true])
    for code in ["zh-CN", "ko", "en"] {
        try app.update("language", ["code": code])
        precondition(app.catalog.language == code)
    }
    file.window?.setContentSize(NSSize(width: 850, height: 540))
    file.execute("Columns")
    try check(file, "compact")
    file.execute("Reveal")
    drain(0.3)
    precondition(app.folders.entries.contains { $0.path == out.canonicalPath })
    try check(file, "folders")
    file.execute("Settings")
    drain(0.35)
    precondition(file.window?.attachedSheet != nil)
    try check(file, "settings")
    file.sheet = nil
    drain(0.35)
    file.window?.close()
    w.window?.close()
    precondition(app.windows.isEmpty)
    print("nanshe macOS UI integration passed")
}
