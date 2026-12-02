import Charts
import SwiftUI

/// Reloads a core query whenever data changes (sync, edits, lock).
struct Query<Content: View>: View {
    @EnvironmentObject var store: Store
    let cmd: String
    var args: [String: Any] = [:]
    @ViewBuilder let content: (J) -> Content
    @State private var data = J(nil)

    var body: some View {
        Group {
            if data.isNil {
                ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
            } else if let e = data.error {
                ContentUnavailableView(e, systemImage: "exclamationmark.triangle")
            } else {
                content(data)
            }
        }
        .task(id: "\(store.revision)|\(jsonString(args))") { data = store.call(cmd, args) }
    }
}

struct Money: View {
    let minor: Int64
    var compact = false
    var sign = false
    var colored = false

    var body: some View {
        Text(Fmt.money(minor, compact: compact, sign: sign))
            .monospacedDigit()
            .foregroundStyle(colored && minor > 0 ? Color.green : .primary)
            .contentTransition(.numericText())
    }
}

struct Card<Content: View>: View {
    var title: String?
    let content: Content

    init(title: String? = nil, @ViewBuilder content: () -> Content) {
        self.title = title
        self.content = content()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if let title { Text(title).font(.headline) }
            content
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(.background.secondary, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
    }
}

struct Dot: View {
    let hex: String
    var body: some View { Circle().fill(Color(hex: hex)).frame(width: 9, height: 9) }
}

extension Color {
    init(hex: String) {
        var v: UInt64 = 0x8E8E93
        Scanner(string: hex.trimmingCharacters(in: CharacterSet(charactersIn: "#"))).scanHexInt64(&v)
        self.init(red: Double((v >> 16) & 0xFF) / 255, green: Double((v >> 8) & 0xFF) / 255, blue: Double(v & 0xFF) / 255)
    }

    /// The two-series chart palette shared with the web app.
    static let series1 = Color(light: 0x257DE0, dark: 0x338CED)
    static let series2 = Color(light: 0xF47230, dark: 0xE76624)
    /// Good and bad news in core sentences, matching the web app's tone colors.
    static let good = Color(light: 0x1F8A3B, dark: 0x3CCF63)
    static let bad = Color(light: 0xD12F2F, dark: 0xFF6B63)

    init(light: UInt32, dark: UInt32) {
        self.init(uiColor: UIColor { t in
            let v = t.userInterfaceStyle == .dark ? dark : light
            return UIColor(red: CGFloat((v >> 16) & 0xFF) / 255, green: CGFloat((v >> 8) & 0xFF) / 255, blue: CGFloat(v & 0xFF) / 255, alpha: 1)
        })
    }
}

struct HideAmountsButton: View {
    @EnvironmentObject var store: Store
    var body: some View {
        Button { store.hideAmounts.toggle() } label: {
            Image(systemName: store.hideAmounts ? "eye.slash" : "eye")
        }
        .accessibilityLabel(Text(store.hideAmounts ? "Show amounts" : "Hide amounts"))
    }
}

/// A transaction row used across views.
struct TxnRow: View {
    let t: J
    var body: some View {
        HStack {
            VStack(alignment: .leading, spacing: 2) {
                Text(t.vendor_name.string.isEmpty ? t.payee.string : t.vendor_name.string).lineLimit(1)
                Text(Fmt.date(t.date.string) + (t.pending.bool ? " · Pending" : "") + (t.is_random.bool ? " · Random" : "")).font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            Money(minor: t.amount.int, colored: true)
        }
    }
}

func monthBounds(_ offset: Int = 0) -> (String, String) {
    let cal = Calendar(identifier: .gregorian)
    let start = cal.date(byAdding: .month, value: offset, to: cal.date(from: cal.dateComponents([.year, .month], from: Date()))!)!
    let end = cal.date(byAdding: DateComponents(month: 1, day: -1), to: start)!
    let f = DateFormatter()
    f.dateFormat = "yyyy-MM-dd"
    f.locale = Locale(identifier: "en_US_POSIX")
    return (f.string(from: start), f.string(from: end))
}

func isoDate(_ s: String) -> Date {
    let f = DateFormatter()
    f.dateFormat = "yyyy-MM-dd"
    f.locale = Locale(identifier: "en_US_POSIX")
    return f.date(from: String(s.prefix(10))) ?? Date()
}

/// How hard a new passphrase is to guess, worked out by the core.
struct StrengthLabel: View {
    @EnvironmentObject var store: Store
    let pass: String
    var body: some View {
        if !pass.isEmpty {
            let r = store.call("pass_strength", ["pass": pass])
            let score = Int(r.score.int)
            let names = ["Very weak", "Weak", "Okay", "Strong", "Very strong"]
            let color: Color = score >= 3 ? .green : score == 2 ? .orange : .red
            VStack(alignment: .leading, spacing: 2) {
                HStack(spacing: 3) {
                    ForEach(0..<4, id: \.self) { i in
                        Capsule().fill(i < max(1, score) ? color : Color.secondary.opacity(0.25)).frame(width: 22, height: 4)
                    }
                    Text(names[min(max(score, 0), 4)]).font(.caption.bold()).foregroundStyle(color)
                }
                if !r.warning.string.isEmpty {
                    Text(r.warning.string + " " + r.suggestion.string).font(.caption).foregroundStyle(.secondary)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}
