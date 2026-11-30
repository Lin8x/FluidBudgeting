import Foundation

enum Fmt {
    static var currency = "USD"
    static var hidden = false

    /// Minor units (cents) to a localized money string.
    static func money(_ minor: Int64, compact: Bool = false, sign: Bool = false) -> String {
        if hidden { return "•••••" }
        let v = Double(minor) / 100
        var style = FloatingPointFormatStyle<Double>.Currency(code: currency)
        if sign { style = style.sign(strategy: .always()) }
        if compact && abs(v) >= 10_000 {
            // "$1.2M" style, which Foundation only offers for currency on iOS 18+.
            let (div, suffix): (Double, String) = abs(v) >= 1_000_000_000 ? (1e9, "B") : abs(v) >= 1_000_000 ? (1e6, "M") : (1e3, "K")
            return (v / div).formatted(style.precision(.significantDigits(1...3))) + suffix
        }
        return v.formatted(style)
    }

    static func date(_ iso: String) -> String {
        let f = DateFormatter()
        f.dateFormat = "yyyy-MM-dd"
        f.locale = Locale(identifier: "en_US_POSIX")
        guard let d = f.date(from: String(iso.prefix(10))) else { return iso }
        return d.formatted(date: .abbreviated, time: .omitted)
    }

    static func percent(_ x: Double) -> String {
        (x / 100).formatted(.percent.precision(.fractionLength(0...1)))
    }

    static var today: String {
        let f = DateFormatter()
        f.dateFormat = "yyyy-MM-dd"
        f.locale = Locale(identifier: "en_US_POSIX")
        return f.string(from: Date())
    }

    static func nowMs() -> UInt64 { UInt64(Date().timeIntervalSince1970 * 1000) }
}
