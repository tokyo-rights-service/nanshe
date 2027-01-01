import SwiftUI

struct Content: View {
    @ObservedObject var w: Workspace
    @ObservedObject var app: Desktop
    var c: Catalog { app.catalog }

    var body: some View {
        VStack(spacing: 0) {
            if let d = w.doc {
                if w.view == "Columns" {
                    Columns(w: w, c: c, d: d).disabled(d.busy)
                } else {
                    results(d)
                }
                Divider()
                status(d)
            } else {
                welcome
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Color(nsColor: .windowBackgroundColor))
        .dropDestination(for: URL.self) { urls, _ in
            app.open(urls)
            return true
        }
        .sheet(item: $w.sheet, onDismiss: w.didDismiss) { sheet in Editor(w: w, app: app, sheet: sheet) }
    }

    private var welcome: some View {
        HStack(spacing: 28) {
            Artwork().frame(maxWidth: 244, maxHeight: 370)
            VStack(alignment: .leading, spacing: 12) {
                Text(c.l("集計して、ファイルを軽く。", "Smaller files, row by row.", "汇总数据，精简文件。", "집계로 파일을 가볍게."))
                    .font(.title.bold())
                Text(
                    c.l(
                        "CSV・TSV・TXT をここにドロップ。必要な列をまとめて、新しいファイルに保存できます。",
                        "Drop CSV, TSV or TXT files here. Group rows and save a new summary file.",
                        "拖入 CSV、TSV 或 TXT 文件，将汇总结果另存为新文件。", "CSV, TSV 또는 TXT 파일을 놓고 집계 결과를 새 파일에 저장하세요.")
                )
                .foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true).padding(.bottom, 10)
                Button {
                    w.execute("Open")
                } label: {
                    Label(c.title("Open"), systemImage: "folder").frame(maxWidth: .infinity, alignment: .leading)
                }.buttonStyle(.borderedProminent).controlSize(.large).help(w.hint("Open"))
                ForEach(["Folder", "Sample"], id: \.self) { id in
                    Button {
                        w.execute(id)
                    } label: {
                        Label(c.title(id), systemImage: symbols[id]!).frame(
                            maxWidth: .infinity, alignment: .leading)
                    }.controlSize(.large).help(w.hint(id))
                }
            }.frame(maxWidth: 295)
        }.padding(24)
    }
    @ViewBuilder func results(_ d: Document) -> some View {
        VSplitView {
            if w.view != "Output", let source = w.source {
                pane("Input", source, d.plan.keys, d.sourceBytes ?? 0, d.encoding + " / " + d.format.uppercased())
            }
            if w.view != "Input", let out = w.result, let report = d.report {
                pane(
                    "Output", out, Array(d.plan.keys.indices), report.bytes, "UTF-8 / " + d.plan.output.uppercased()
                )
            }
        }
        Divider()
        HStack {
            Button {
                w.execute("Columns")
            } label: {
                Label(c.title("Columns"), systemImage: "chevron.backward")
            }
            Spacer()
            if w.enabled("Stop") {
                Button(c.title("Stop")) { w.execute("Stop") }
            } else {
                Button(c.title("Run")) { w.execute("Run") }.disabled(!w.enabled("Run"))
                Button(c.title("Save")) { w.execute("Save") }.buttonStyle(.borderedProminent).disabled(
                    !w.enabled("Save"))
            }
        }.padding(12)
    }
    func pane(_ id: String, _ preview: Preview, _ keys: [Int], _ bytes: Int, _ format: String) -> some View {
        VStack(spacing: 0) {
            HStack {
                Label(c.title(id), systemImage: symbols[id]!).font(.headline)
                Text(bytes.bytes).foregroundStyle(.secondary)
                Spacer()
                Text(format).font(.callout).foregroundStyle(.secondary)
            }.padding(.horizontal, 14).frame(height: 34)
            GridView(preview: preview, keys: keys).id(id)
        }.frame(maxWidth: .infinity, minHeight: 112, maxHeight: .infinity)
    }
    func status(_ d: Document) -> some View {
        HStack(spacing: 10) {
            if d.busy {
                ProgressView().controlSize(.small)
                if !d.saving { Button(c.title("Stop")) { w.execute("Stop") } }
                Text(
                    d.saving
                        ? c.l("保存中", "Saving", "正在保存", "저장 중")
                        : c.l("集計中", "Processing", "处理中", "집계 중") + "  " + w.progress.grouped)
            } else if !d.error.isEmpty {
                Label(d.error, systemImage: "exclamationmark.triangle").foregroundStyle(.red).textSelection(
                    .enabled
                ).help(d.error)
            } else if let saved = d.saved {
                Button {
                    NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: saved)])
                } label: {
                    Label(c.l("保存しました", "Saved", "已保存", "저장됨") + "  " + saved, systemImage: "checkmark.circle.fill")
                }.buttonStyle(.plain).foregroundStyle(.green).help(saved)
            } else if let size = d.sourceBytes {
                if let report = d.report {
                    Text(
                        c.l("行数", "Rows", "行数", "행 수") + "  " + report.rows.grouped + " → " + report.groups.grouped
                    ).bold()
                    Text(size.bytes + " → " + report.bytes.bytes)
                    let delta = 100 * (Double(report.bytes) / Double(max(1, size)) - 1)
                    Text(String(format: "%+.1f%%", delta)).foregroundStyle(delta <= 0 ? Color.green : Color.orange)
                        .bold()
                } else {
                    Text(size.bytes + "   ·   " + d.encoding)
                }
                Spacer(minLength: 0)
                if let index = d.pattern, c.patterns.indices.contains(index) {
                    Label(c.patterns[index].name, systemImage: "bookmark.fill").foregroundStyle(Color.accentColor)
                }
                Text(c.l("プレビュー上限", "Preview limit", "预览上限", "미리보기 한도") + " " + String(c.limit)).foregroundStyle(
                    .secondary)
            }
            Spacer(minLength: 0).frame(width: 0)
        }.font(.callout).monospacedDigit().lineLimit(2).frame(
            maxWidth: .infinity, minHeight: 30, alignment: .leading
        ).padding(.horizontal, 14)
    }
}

struct Artwork: View {
    @Environment(\.colorScheme) private var scheme
    var body: some View {
        if let raw = nanshe_art(),
            let provider = CGDataProvider(data: Data(bytes: raw, count: 396 * 600 * 4) as CFData),
            let image = CGImage(
                width: 396, height: 600, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: 396 * 4,
                space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue), provider: provider,
                decode: nil, shouldInterpolate: true, intent: .defaultIntent),
            let bird = image.cropping(to: CGRect(x: 0, y: 0, width: 396, height: 503)),
            let logo = image.cropping(to: CGRect(x: 0, y: 503, width: 396, height: 97))
        {
            VStack(spacing: 0) {
                Image(decorative: bird, scale: 1).resizable().scaledToFit()
                Image(decorative: logo, scale: 1).renderingMode(.template).resizable().scaledToFit()
                    .foregroundStyle(scheme == .dark ? Color.white : Color(red: 0.38, green: 0.11, blue: 0.04))
            }.aspectRatio(0.66, contentMode: .fit)
        }
    }
}

struct Columns: View {
    @ObservedObject var w: Workspace
    let c: Catalog
    let d: Document
    @FocusState private var searching: Bool
    var plan: Plan { d.plan }
    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 12) {
                format(d.format) { w.reload(format: $0) }
                Picker("", selection: Binding(get: { d.encoding }, set: { w.reload(encoding: $0) })) {
                    ForEach(["UTF-8", "Shift_JIS", "GBK", "EUC-KR"], id: \.self) { Text($0) }
                }.labelsHidden().frame(width: 110)
                Toggle(
                    c.l("先頭行を列名にする", "First row as headers", "首行为列名", "첫 행을 열 이름으로"),
                    isOn: Binding(get: { d.header }, set: { w.reload(header: $0) }))
                Spacer()
                Button {
                    w.reload()
                } label: {
                    Label(c.title("Reload"), systemImage: "arrow.clockwise")
                }
            }.padding(12)
            Divider()
            if let source = w.source {
                HStack {
                    Text(c.title("Columns")).font(.title3.bold())
                    Text(String(source.headers.count)).foregroundStyle(.secondary)
                    Spacer()
                    TextField(c.title("Find"), text: $w.query).textFieldStyle(.roundedBorder).frame(maxWidth: 180)
                        .focused($searching).onExitCommand {
                            w.query = ""
                            searching = false
                        }
                        .onAppear {
                            if w.focusSearch {
                                searching = true
                                w.focusSearch = false
                            }
                        }
                        .onChange(of: w.focusSearch) { flag in
                            if flag {
                                searching = true
                                w.focusSearch = false
                            }
                        }
                    if !w.query.isEmpty {
                        Button {
                            w.query = ""
                        } label: {
                            Image(systemName: "xmark.circle.fill")
                        }.buttonStyle(.plain).help(c.title("ClearFind"))
                    }
                    Button(c.title("PatternsList")) { w.execute("PatternsList") }
                    Button(c.title("Register")) { w.execute("Register") }.disabled(plan.empty)
                }.padding(12)
                columnTable(source)
                Divider()
                footer(source)
            } else {
                Spacer()
            }
        }
    }
    func format(_ value: String, _ set: @escaping (String) -> Void) -> some View {
        Picker("", selection: Binding(get: { value }, set: set)) {
            Text("CSV").tag("csv")
            Text("TSV").tag("tsv")
        }.labelsHidden().pickerStyle(.segmented).frame(width: 110)
    }
    func columnTable(_ source: Preview) -> some View {
        GeometryReader { geo in
            let count = geo.size.width > 790 ? 3 : geo.size.width > 655 ? 2 : 1
            VStack(spacing: 0) {
                HStack(spacing: 10) {
                    Text(c.l("列名", "Column", "列名", "열 이름")).frame(maxWidth: .infinity, alignment: .leading)
                    ForEach(0..<count, id: \.self) { i in
                        Text(c.l("\(i+1)件目", "Row \(i+1)", "第 \(i+1) 行", "\(i+1)행")).frame(
                            maxWidth: .infinity, alignment: .leading)
                    }
                    Text(c.l("グループキー", "Group key", "分组列", "그룹 키")).frame(width: 104)
                    Text(c.l("集計方法", "Metrics", "统计方式", "집계 방식")).frame(width: 174)
                }.font(.callout.weight(.medium)).foregroundStyle(.secondary).padding(.horizontal, 14).frame(
                    height: 30)
                Divider()
                ScrollView {
                    LazyVStack(spacing: 0) {
                        ForEach(
                            source.headers.indices.filter {
                                w.query.isEmpty || source.headers[$0].localizedCaseInsensitiveContains(w.query)
                            }, id: \.self
                        ) { col in
                            row(source, col, count)
                            Divider()
                        }
                    }
                }.background(Color(nsColor: .textBackgroundColor))
            }
        }
    }
    func row(_ source: Preview, _ col: Int, _ count: Int) -> some View {
        let order = plan.keys.firstIndex(of: col)
        let metrics = plan.metrics(col)
        let label = metrics.map { c.metric($0.op) }.joined(separator: " · ")
        return HStack(spacing: 10) {
            Text(source.headers[col]).fontWeight(.medium).frame(maxWidth: .infinity, alignment: .leading).help(
                source.headers[col])
            ForEach(0..<count, id: \.self) { i in
                let value = i < source.rows.count ? source.rows[i][col] : ""
                Text(value).foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading).help(
                    String(value.prefix(2048)))
            }
            Toggle(
                order.map { String($0 + 1) } ?? "  ",
                isOn: Binding(get: { order != nil }, set: { _ in w.change("key", ["col": col]) })
            )
            .disabled(!metrics.isEmpty).frame(width: 104).accessibilityLabel(source.headers[col])
            if order != nil {
                Image(systemName: "lock").foregroundStyle(.tertiary).frame(width: 174)
                    .help(c.l("先にキーを解除してください", "Clear the key first", "请先取消分组列", "먼저 키를 해제하세요"))
            } else {
                Button {
                    w.editMetrics(col)
                } label: {
                    HStack {
                        Image(systemName: metrics.isEmpty ? "plus" : "function")
                        Text(metrics.isEmpty ? c.title("Add") : label)
                        Spacer(minLength: 0)
                        Image(systemName: "chevron.right").font(.caption)
                    }.foregroundStyle(metrics.isEmpty ? Color.secondary : Color.accentColor)
                }.frame(width: 174).help(label.isEmpty ? c.title("Add") : label)
            }
        }.lineLimit(1).padding(.horizontal, 14).frame(height: 43)
            .background(order == nil ? Color.clear : Color.accentColor.opacity(0.075))
    }
    func footer(_ source: Preview) -> some View {
        let rows = plan.metrics.first { $0.op == "rows" }
        let order = plan.keys.map { source.headers[$0] }.joined(separator: " → ")
        return VStack(spacing: 12) {
            HStack {
                Toggle(
                    c.l("行数を追加", "Add row count", "添加行数", "행 수 추가"),
                    isOn: Binding(get: { rows != nil }, set: { w.change("rows", $0 ? ["alias": ""] : [:]) }))
                if let rows { Button(rows.alias.isEmpty ? "rows" : rows.alias) { w.sheet = .rows }.lineLimit(1) }
                Spacer()
                Text(c.l("出力形式", "Output", "输出格式", "출력 형식"))
                format(plan.output) { w.change("output", ["format": $0]) }
                Text("UTF-8").foregroundStyle(.secondary)
            }
            HStack {
                Label(order.isEmpty ? c.l("全体", "Grand total", "总计", "전체 합계") : order, systemImage: "key")
                    .lineLimit(1).help(order)
                Spacer()
                Text(c.l("集計", "Metrics", "统计", "집계") + "  " + String(plan.metrics.count)).foregroundStyle(
                    .secondary)
                Button(c.title("Run")) { w.execute("Run") }.buttonStyle(.borderedProminent).disabled(
                    !w.enabled("Run")
                ).help(w.hint("Run"))
            }
        }.padding(14)
    }
}
