import Foundation

/// A loosely typed JSON value. The core speaks JSON, so views read what they need.
@dynamicMemberLookup
struct J: Equatable {
    let raw: Any?

    init(_ raw: Any?) { self.raw = raw is NSNull ? nil : raw }

    init(data: Data) {
        self.init(try? JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed]))
    }

    init(string: String) { self.init(data: Data(string.utf8)) }

    subscript(dynamicMember key: String) -> J { self[key] }
    subscript(key: String) -> J { J((raw as? [String: Any])?[key]) }
    subscript(i: Int) -> J {
        guard let a = raw as? [Any], i >= 0, i < a.count else { return J(nil) }
        return J(a[i])
    }

    var isNil: Bool { raw == nil }
    var string: String { (raw as? String) ?? (raw.map { "\($0)" } ?? "") }
    var int: Int64 { (raw as? NSNumber)?.int64Value ?? Int64(string) ?? 0 }
    var double: Double { (raw as? NSNumber)?.doubleValue ?? Double(string) ?? 0 }
    var bool: Bool { (raw as? NSNumber)?.boolValue ?? false }
    var array: [J] { ((raw as? [Any]) ?? []).map { J($0) } }
    var dict: [String: J] { ((raw as? [String: Any]) ?? [:]).mapValues { J($0) } }
    var error: String? { self["error"].raw as? String }

    static func == (a: J, b: J) -> Bool {
        guard let x = a.raw, let y = b.raw else { return a.raw == nil && b.raw == nil }
        return (x as AnyObject).isEqual(y)
    }
}

extension J: Identifiable {
    var id: String { self["id"].string }
}

func jsonString(_ v: Any) -> String {
    guard let d = try? JSONSerialization.data(withJSONObject: v, options: [.fragmentsAllowed]) else { return "null" }
    return String(decoding: d, as: UTF8.self)
}

/// Readable text for any error, including the core's.
func describe(_ e: Error) -> String {
    if case let CoreError.Failed(message) = e { return message }
    return e.localizedDescription
}
