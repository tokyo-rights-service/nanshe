import Foundation
import SwiftUI

typealias Fields = [String: Any]

struct Failure: LocalizedError, Decodable {
    let failure: String
    var errorDescription: String? { failure }
}

enum Core {
    static func call<T: Decodable>(_ action: String, _ fields: Fields = [:], id: Int = 0) throws -> T {
        var args = fields
        args["action"] = action
        args["id"] = id
        let data = try JSONSerialization.data(withJSONObject: args)
        let request = String(decoding: data, as: UTF8.self)
        guard let p = request.withCString({ nanshe_call($0) }) else { throw Failure(failure: "No response") }
        defer { nanshe_free(p) }
        let reply = Data(bytes: p, count: strlen(p))
        let decoder = JSONDecoder()
        if let error = try? decoder.decode(Failure.self, from: reply) { throw error }
        return try decoder.decode(T.self, from: reply)
    }

    static func send(_ action: String, _ fields: Fields = [:], id: Int = 0) throws {
        let _: Bool? = try call(action, fields, id: id)
    }
}

struct Command: Decodable, Identifiable {
    let id, title: String
    let labels: [String]
}
struct Operation: Decodable, Identifiable {
    let id, title: String
    let numeric: Bool
}
struct Pattern: Decodable {
    let name: String
    let auto: Bool
}
struct Catalog: Decodable {
    let choice, language, version, warning: String
    let dark: Bool
    let width: CGFloat?
    let limit: Int
    let groups: [[Command]]
    let heads: [String]
    let operations: [Operation]
    let patterns: [Pattern]

    func title(_ id: String) -> String {
        groups.joined().first { $0.id == id }?.title ?? id
    }
    func metric(_ id: String) -> String { operations.first { $0.id == id }?.title ?? id }
    func l(_ ja: String, _ en: String, _ zh: String, _ ko: String) -> String {
        switch language {
        case "ja": return ja
        case "zh-CN": return zh
        case "ko": return ko
        default: return en
        }
    }
}

struct Metric: Codable, Equatable {
    let col: Int
    let op: String
    var alias = ""
    var percentile = 95
    var separator = " | "

    func name(_ headers: [String]) -> String {
        if !alias.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { return alias }
        if op == "rows" { return op }
        return headers[col] + "_" + (op == "percentile" ? "p\(percentile)" : op)
    }
}
struct Plan: Decodable {
    let output: String
    let keys: [Int]
    let metrics: [Metric]
    var empty: Bool { keys.isEmpty && metrics.isEmpty }
    func metrics(_ col: Int) -> [Metric] { metrics.filter { $0.op != "rows" && $0.col == col } }
}
struct Preview: Decodable {
    let headers: [String]
    let rows: [[String]]
}
struct Report: Decodable {
    let rows, groups, bytes: Int
}
struct ProgressReply: Decodable { let rows: Int? }
struct Document: Decodable {
    let id: Int
    let name, format, encoding, error: String
    let header, normalized, undo, redo, busy, saving: Bool
    let path, saved: String?
    let sourceBytes, pattern: Int?
    let report: Report?
    let plan: Plan
    let compatible: [Bool]
    var valid: Bool { !busy && sourceBytes != nil }
}

extension Int {
    var grouped: String { formatted(.number.locale(Locale(identifier: "en_US"))) }
    var bytes: String { grouped + " B" }
}

// Use the property wrapper even on command-line SDKs without SwiftUI macro plug-ins.
typealias LocalState<Value> = SwiftUI.State<Value>
