import SwiftUI

struct PatternRow: View {
    @ObservedObject var w: Workspace
    let c: Catalog
    let index: Int
    @LocalState var confirming = false
    var body: some View {
        let p = c.patterns[index]
        let enabled =
            w.doc?.valid == true && w.doc?.compatible.indices.contains(index) == true
            && w.doc?.compatible[index] == true
        HStack {
            Button {
                w.change("apply", ["index": index])
                w.view = "Columns"
                w.sheet = nil
            } label: {
                Label(
                    p.name,
                    systemImage: w.doc?.pattern == index
                        ? "checkmark.circle.fill" : p.auto ? "bolt.fill" : "bookmark"
                )
                .lineLimit(1).frame(maxWidth: .infinity, alignment: .leading).contentShape(Rectangle())
            }.disabled(!enabled).help(p.name)
            Button {
                confirming = true
            } label: {
                Image(systemName: "xmark.circle")
            }.help(c.l("削除", "Remove", "删除", "삭제"))
        }.buttonStyle(.plain)
            .alert(p.name, isPresented: $confirming) {
                Button(c.l("削除", "Remove", "删除", "삭제"), role: .destructive) {
                    do { try w.desktop.update("remove", ["index": index]) } catch { w.desktop.report(error) }
                }
                Button(c.l("キャンセル", "Cancel", "取消", "취소"), role: .cancel) {}
            } message: {
                Text(c.l("登録パターンを削除しますか？", "Remove this saved pattern?", "删除此模式？", "저장된 패턴을 삭제할까요?"))
            }
    }
}

struct Editor: View {
    @ObservedObject var w: Workspace
    @ObservedObject var app: Desktop
    let sheet: Sheet
    @LocalState var text = ""
    @LocalState var auto = true
    @LocalState var metrics: [Metric] = []
    @LocalState var error = ""
    @LocalState var selected = 0
    @FocusState var focus: Bool
    var c: Catalog { app.catalog }

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            switch sheet {
            case .settings: settings
            case .patterns: patterns
            case .register: register
            case .palette: palette
            case .metrics(let col, let numeric): methods(col, numeric)
            case .rows:
                Text(c.l("行数の出力名", "Row count name", "行数输出名", "행 수 출력 이름")).font(.headline)
                TextField("rows", text: $text).focused($focus)
                buttons {
                    w.change("rows", ["alias": text])
                    w.sheet = nil
                }
            }
            if !error.isEmpty { Text(error).foregroundStyle(.red) }
        }.padding(22)
            .frame(width: width)
            .background(Color(nsColor: .windowBackgroundColor))
            .onAppear {
                if case .metrics(let col, _) = sheet { metrics = w.doc?.plan.metrics(col) ?? [] }
                if case .rows = sheet { text = w.doc?.plan.metrics.first { $0.op == "rows" }?.alias ?? "" }
                if case .register = sheet, let d = w.doc, let headers = w.source?.headers {
                    text = String(d.plan.keys.map { headers[$0] }.joined(separator: " · ").prefix(60))
                }
                focus = true
            }
    }
    var width: CGFloat {
        switch sheet {
        case .metrics: return 704
        case .palette, .register: return 510
        default: return 405
        }
    }
    func buttons(_ action: (() -> Void)? = nil) -> some View {
        HStack {
            Spacer()
            Button(action == nil ? c.l("閉じる", "Close", "关闭", "닫기") : c.l("キャンセル", "Cancel", "取消", "취소")) {
                w.sheet = nil
            }
            .keyboardShortcut(.cancelAction)
            if let action {
                Button(c.l("適用", "Apply", "应用", "적용"), action: action).keyboardShortcut(.defaultAction)
            }
        }
    }
    var settings: some View {
        VStack(alignment: .leading, spacing: 18) {
            Label(c.title("Settings"), systemImage: "gearshape").font(.title2.bold())
            Picker(
                c.l("表示言語", "Language", "显示语言", "표시 언어"),
                selection: Binding(
                    get: { c.choice },
                    set: { value in
                        update("language", ["code": value])
                    })
            ) {
                Text(c.l("システム設定", "System default", "跟随系统", "시스템 기본값")).tag("auto")
                Text("日本語").tag("ja")
                Text("English").tag("en")
                Text("简体中文").tag("zh-CN")
                Text("한국어").tag("ko")
            }
            Picker(
                c.l("外観", "Appearance", "外观", "화면 모드"),
                selection: Binding(get: { c.dark }, set: { update("theme", ["dark": $0]) })
            ) {
                Text(c.l("ライト", "Light", "浅色", "라이트")).tag(false)
                Text(c.l("ダーク", "Dark", "深色", "다크")).tag(true)
            }.pickerStyle(.segmented)
            Divider()
            Text("nanshe  " + c.version).foregroundStyle(.secondary)
            buttons()
        }
    }
    func update(_ action: String, _ fields: Fields) {
        do {
            try app.update(action, fields)
            error = ""
        } catch { self.error = error.localizedDescription }
    }
    var patterns: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text(c.title("PatternsList")).font(.title2.bold())
            if c.patterns.isEmpty {
                Text(c.l("登録パターンはありません", "No saved patterns", "没有已保存的模式", "저장된 패턴이 없습니다")).foregroundStyle(
                    .secondary)
            }
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    ForEach(c.patterns.indices, id: \.self) { i in
                        PatternRow(w: w, c: c, index: i)
                        Divider()
                    }
                }
            }.frame(height: 210)
            buttons()
        }
    }
    @ViewBuilder var register: some View {
        if let d = w.doc, let headers = w.source?.headers {
            Text(c.title("Register")).font(.title2.bold())
            TextField(c.l("名前", "Name", "名称", "이름"), text: $text).focused($focus)
            let names = d.plan.keys.map { headers[$0] } + d.plan.metrics.map { $0.name(headers) }
            Text(names.joined(separator: "   ·   ")).lineLimit(5).help(names.joined(separator: ", "))
            Text(
                !d.header
                    ? c.l("列数と位置で照合", "Match column count and position", "按列数和位置匹配", "열 개수 및 위치 일치")
                    : d.normalized
                        ? c.l("元の列名と順序で照合", "Match original headers in order", "按原始列名和顺序匹配", "원래 열 이름과 순서 일치")
                        : c.l(
                            "列名の組み合わせで照合", "Match all column names in any order", "匹配所有列名，顺序不限",
                            "순서와 무관하게 모든 열 이름 일치")
            ).foregroundStyle(.secondary)
            Toggle(
                c.l("一致するファイルに自動適用", "Apply automatically to matching files", "自动应用于匹配的文件", "일치하는 파일에 자동 적용"),
                isOn: $auto)
            buttons {
                do {
                    try app.update("register", ["name": text, "auto": auto], id: d.id)
                    w.sheet = nil
                } catch { self.error = error.localizedDescription }
            }
        }
    }
    @ViewBuilder func methods(_ col: Int, _ numeric: Bool) -> some View {
        if let headers = w.source?.headers, headers.indices.contains(col) {
            HStack {
                Text(headers[col]).font(.title2.bold()).lineLimit(1)
                Spacer()
                Button(c.l("選択を解除", "Clear selection", "清空选择", "선택 해제")) { metrics = [] }
            }
            if !numeric {
                Text(
                    c.l(
                        "数値以外の値があります", "The preview contains non-numeric values", "预览中包含非数字值",
                        "미리보기에 숫자가 아닌 값이 있습니다")
                ).foregroundStyle(.secondary)
            }
            LazyVGrid(
                columns: Array(repeating: GridItem(.flexible(), alignment: .leading), count: 3),
                alignment: .leading, spacing: 9
            ) {
                ForEach(c.operations.filter { $0.id != "rows" }) { op in
                    let on = metrics.contains { $0.op == op.id }
                    Toggle(
                        op.title,
                        isOn: Binding(
                            get: { on },
                            set: { flag in
                                if flag {
                                    metrics.append(Metric(col: col, op: op.id))
                                } else {
                                    metrics.removeAll { $0.op == op.id }
                                }
                            })
                    ).disabled(!numeric && op.numeric && !on)
                }
            }
            Divider()
            ScrollView {
                VStack(spacing: 8) {
                    ForEach(metrics.indices, id: \.self) { i in
                        metricRow(i, headers)
                    }
                }
            }.frame(height: 135)
            buttons {
                do {
                    let encoded = try JSONSerialization.jsonObject(with: JSONEncoder().encode(metrics))
                    w.change("metrics", ["col": col, "metrics": encoded])
                    w.sheet = nil
                } catch { self.error = error.localizedDescription }
            }
        }
    }
    func binding<T>(_ i: Int, _ key: WritableKeyPath<Metric, T>) -> Binding<T> {
        let prior = metrics[i][keyPath: key]
        return Binding(
            get: { metrics.indices.contains(i) ? metrics[i][keyPath: key] : prior },
            set: { if metrics.indices.contains(i) { metrics[i][keyPath: key] = $0 } })
    }
    func metricRow(_ i: Int, _ headers: [String]) -> some View {
        let m = metrics[i]
        return HStack {
            Text(c.metric(m.op)).frame(width: 150, alignment: .leading)
            if m.op == "percentile" {
                Stepper("\(m.percentile)%", value: binding(i, \.percentile), in: 0...100).frame(width: 90)
            }
            if ["join", "unique"].contains(m.op) {
                TextField(c.l("区切り", "Separator", "分隔符", "구분자"), text: binding(i, \.separator)).frame(width: 90)
            }
            Text(c.l("出力名", "Output name", "输出列名", "출력 이름")).foregroundStyle(.secondary)
            TextField(m.name(headers), text: binding(i, \.alias))
            Button {
                metrics.append(m)
            } label: {
                Image(systemName: "plus")
            }.help(c.title("Add"))
            Button {
                metrics.remove(at: i)
            } label: {
                Image(systemName: "minus")
            }
        }
    }
    var matches: [Command] {
        var seen = Set<String>()
        return c.groups.joined().filter { cmd in
            guard cmd.id != "Palette", seen.insert(cmd.id).inserted else { return false }
            return text.isEmpty || cmd.labels.contains { $0.localizedCaseInsensitiveContains(text) }
                || w.hint(cmd.id).localizedCaseInsensitiveContains(text)
                || shortcuts[cmd.id]?.searchName.localizedCaseInsensitiveContains(text) == true
        }
    }
    var palette: some View {
        let items = matches
        return VStack(alignment: .leading, spacing: 10) {
            SearchField(
                prompt: c.title("Palette"), text: $text, autofocus: true,
                move: { delta in
                    if !items.isEmpty { selected = (selected + items.count + delta) % items.count }
                },
                submit: {
                    if items.indices.contains(selected) { choose(items[selected].id) }
                }
            ).onChange(of: text) { _ in selected = 0 }
            ScrollViewReader { proxy in
                ScrollView {
                    VStack(spacing: 1) {
                        ForEach(items.indices, id: \.self) { i in
                            let item = items[i]
                            Button {
                                choose(item.id)
                            } label: {
                                HStack {
                                    Text(item.title)
                                    Spacer()
                                    Text(shortcuts[item.id]?.hint ?? "").foregroundStyle(.secondary)
                                }
                                .padding(7).contentShape(Rectangle())
                                .background(
                                    i == selected ? Color.accentColor.opacity(0.17) : Color.clear,
                                    in: RoundedRectangle(cornerRadius: 6))
                            }.buttonStyle(.plain).disabled(!w.enabled(item.id)).id(i)
                        }
                    }
                }.onChange(of: selected) { proxy.scrollTo($0) }
            }.frame(height: 310)
            buttons()
        }
    }
    func choose(_ id: String) {
        guard w.enabled(id) else { return }
        w.pendingCommand = id
        w.sheet = nil
    }
}
