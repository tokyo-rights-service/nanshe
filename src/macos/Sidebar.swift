import SwiftUI

struct Entry: Decodable, Identifiable {
    let path: String
    let depth: Int
    let dir: Bool
    let error: String?
    var id: String { path }
    var name: String { URL(fileURLWithPath: path).lastPathComponent }
}

@MainActor final class Folders: ObservableObject {
    var roots = [String]()
    var expanded = Set<String>()
    @Published var entries = [Entry]()
    @Published var filter = ""
    @Published var revealPath: String?
    private var revision = 0

    func add(_ path: String) {
        if !roots.contains(path) { roots.append(path) }
        expanded.insert(path)
        scan()
    }
    func reveal(_ path: String) {
        filter = ""
        var dir = URL(fileURLWithPath: path).deletingLastPathComponent()
        if !roots.contains(where: { path.hasPrefix($0 + "/") }) { roots.append(dir.path) }
        while true {
            expanded.insert(dir.path)
            if roots.contains(dir.path) || dir.path == "/" { break }
            dir.deleteLastPathComponent()
        }
        revealPath = path
        scan()
    }
    func scan() {
        revision += 1
        let current = revision
        let roots = roots
        let expanded = Array(expanded)
        Task {
            do {
                let rows = try await Task.detached(priority: .userInitiated) { () throws -> [Entry] in
                    try Core.call("scan", ["tree": ["roots": roots, "expanded": expanded]])
                }.value
                guard current == revision else { return }
                var seen = Set<String>()
                entries = rows.filter { seen.insert($0.path).inserted }
            } catch { if current == revision { Desktop.shared.report(error) } }
        }
    }
}

struct Sidebar: View {
    @ObservedObject var w: Workspace
    @ObservedObject var app: Desktop
    @ObservedObject var folders: Folders
    @LocalState var selected: String?
    @FocusState var listFocused: Bool
    var c: Catalog { app.catalog }
    var visible: [Entry] {
        folders.entries.filter {
            $0.dir || folders.filter.isEmpty || $0.name.localizedCaseInsensitiveContains(folders.filter)
        }
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text(c.title("Folders")).font(.headline).lineLimit(1)
                Spacer()
                Button {
                    folders.scan()
                } label: {
                    Image(systemName: "arrow.clockwise")
                }.help(c.title("Reload"))
                Button {
                    w.execute("Folder")
                } label: {
                    Image(systemName: "folder.badge.plus")
                }.help(w.hint("Folder"))
            }.buttonStyle(.borderless).padding(.horizontal, 12).padding(.top, 10)
            SearchField(
                prompt: c.l("絞込", "Filter", "筛选", "필터"), text: $folders.filter,
                move: { delta in
                    let files = visible.filter { !$0.dir }
                    selected = delta > 0 ? files.first?.id : files.last?.id
                    listFocused = selected != nil
                },
                submit: {
                    if let file = visible.first(where: { !$0.dir }) { activate(file) }
                }
            ).padding(.horizontal, 10)
            if folders.roots.isEmpty {
                VStack(spacing: 10) {
                    Spacer()
                    Image(systemName: "folder.badge.plus").font(.system(size: 32)).foregroundStyle(.secondary)
                    Text(c.l("ここにフォルダをドロップ", "Drop a folder here", "将文件夹拖到此处", "여기에 폴더 놓기"))
                        .font(.callout).foregroundStyle(.secondary).multilineTextAlignment(.center)
                    Button(c.title("Folder")) { w.execute("Folder") }
                    Spacer()
                }.frame(maxWidth: .infinity)
            } else {
                ScrollViewReader { proxy in
                    List(visible, selection: $selected) { entry in
                        HStack(spacing: 5) {
                            if entry.dir {
                                Image(
                                    systemName: folders.expanded.contains(entry.path)
                                        ? "chevron.down" : "chevron.right"
                                ).font(.caption)
                            }
                            Image(
                                systemName: entry.error != nil
                                    ? "exclamationmark.triangle" : entry.dir ? "folder" : "doc.text")
                            Text(entry.name).lineLimit(1).truncationMode(.middle)
                            Spacer(minLength: 0)
                            if entry.depth == 0 {
                                Button {
                                    folders.roots.removeAll { $0 == entry.path }
                                    folders.scan()
                                } label: {
                                    Image(systemName: "xmark.circle")
                                }.buttonStyle(.borderless)
                            }
                        }.padding(.leading, CGFloat(entry.depth) * 10).contentShape(Rectangle()).help(
                            entry.error ?? entry.path
                        )
                        .onTapGesture { activate(entry) }
                    }.listStyle(.sidebar).focused($listFocused)
                        .onChange(of: folders.entries.map(\.path)) { _ in
                            if let path = folders.revealPath {
                                selected = path
                                proxy.scrollTo(path)
                                folders.revealPath = nil
                            }
                        }
                        .onChange(of: folders.revealPath) { path in
                            if let path, visible.contains(where: { $0.path == path }) {
                                selected = path
                                proxy.scrollTo(path)
                                folders.revealPath = nil
                            }
                        }
                        .onChange(of: selected) { path in if let path { proxy.scrollTo(path) } }
                        .background {
                            if listFocused {
                                Button("") {
                                    if let e = visible.first(where: { $0.id == selected }) { activate(e) }
                                }
                                .keyboardShortcut(.return, modifiers: []).opacity(0).accessibilityHidden(true)
                            }
                        }
                }
            }
            Divider()
            Button {
                w.execute("PatternsList")
            } label: {
                Label(c.title("PatternsList"), systemImage: "bookmark")
            }.buttonStyle(.borderless).padding(.horizontal, 12)
            if c.patterns.isEmpty {
                Text(c.l("未登録", "No patterns yet", "暂无模式", "등록된 패턴 없음")).foregroundStyle(.secondary).padding(
                    .horizontal, 12
                ).padding(.bottom, 12)
            } else {
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 7) {
                        ForEach(c.patterns.indices, id: \.self) { i in
                            PatternRow(w: w, c: c, index: i)
                        }
                    }.padding(.horizontal, 12)
                }.frame(maxHeight: 150)
            }
        }.padding(.bottom, 8)
            .foregroundStyle(c.dark ? Color.white.opacity(0.93) : Color.black.opacity(0.87))
            .environment(\.colorScheme, c.dark ? .dark : .light)
            .dropDestination(for: URL.self) { urls, _ in
                app.open(urls)
                return true
            }
    }
    func activate(_ entry: Entry) {
        selected = entry.path
        if entry.dir {
            if !folders.expanded.insert(entry.path).inserted { folders.expanded.remove(entry.path) }
            folders.scan()
        } else {
            app.open([URL(fileURLWithPath: entry.path)], fromFolder: true)
        }
    }
}
