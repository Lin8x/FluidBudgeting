import SwiftUI

/// Automate a budget split (50/30/20 and friends): what moves where each payday, and how to
/// set up the automatic transfers at your bank, app or payroll system.
struct TransfersView: View {
    @EnvironmentObject var store: Store
    @AppStorage("transferBank") private var bank = "other"
    @State private var incomeText = ""

    private var args: [String: Any] {
        let v = Double(incomeText.filter { "0123456789.".contains($0) }) ?? 0
        return v > 0 ? ["income": Int((v * 100).rounded())] : [:]
    }

    var body: some View {
        Query(cmd: "transfers", args: args) { p in
            List {
                splitSection(p)
                if p.income.int > 0 {
                    bucketsSection(p)
                    todoSection(p)
                    guideSection(p)
                } else {
                    Text("Enter your take-home pay above (or connect an account) to see each transfer.").foregroundStyle(.secondary)
                }
            }
        }
        .navigationTitle("Automate")
    }

    private func isOn(_ p: J, _ s: J) -> Bool {
        p.split.needs.int == s.needs.int && p.split.wants.int == s.wants.int && p.split.save.int == s.save.int
    }

    @ViewBuilder private func splitSection(_ p: J) -> some View {
        SwiftUI.Section {
            Text("Pick a split, then set it up once at your bank or payroll so it happens on its own every payday.")
                .font(.subheadline).foregroundStyle(.secondary)
            ForEach(p.presets.array) { s in
                Button {
                    store.setSetting("split", ["needs": s.needs.int, "wants": s.wants.int, "save": s.save.int])
                } label: {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(s.name.string).bold()
                            Text(s.about.string).font(.caption).foregroundStyle(.secondary)
                        }
                        Spacer()
                        if isOn(p, s) { Image(systemName: "checkmark").foregroundStyle(.tint) }
                    }
                }
                .buttonStyle(.plain)
            }
            Picker("I'm paid", selection: Binding(get: { p.freq.string }, set: { store.setSetting("pay_freq", $0) })) {
                ForEach(p.freqs.array) { f in Text(f.name.string).tag(f.id) }
            }
            TextField("Take-home pay a month (\(Fmt.money(p.income.int)))", text: $incomeText).keyboardType(.decimalPad)
        }
    }

    @ViewBuilder private func bucketsSection(_ p: J) -> some View {
        SwiftUI.Section("Each paycheck") {
            ForEach(Array(p.buckets.array.enumerated()), id: \.offset) { _, b in
                TransferBucketRow(b: b, now: p.now)
            }
        }
    }

    @ViewBuilder private func todoSection(_ p: J) -> some View {
        SwiftUI.Section("What to set up") {
            ForEach(p.transfers.array) { x in
                let done = p.done.array.contains { $0.string == x.id }
                Button {
                    let list = p.done.array.map(\.string)
                    store.setSetting("transfers_done", done ? list.filter { $0 != x.id } : list + [x.id])
                } label: {
                    HStack(alignment: .top) {
                        Image(systemName: done ? "checkmark.circle.fill" : "circle").foregroundStyle(done ? Color.green : Color.secondary)
                        md(x.text.string).strikethrough(done)
                    }
                }
                .buttonStyle(.plain)
            }
        }
    }

    @ViewBuilder private func guideSection(_ p: J) -> some View {
        SwiftUI.Section("How to set it up") {
            Picker("Where you bank or get paid", selection: $bank) {
                ForEach(p.guides.array) { g in Text(g.name.string).tag(g.id) }
            }
            if let g = p.guides.array.first(where: { $0.id == bank }) {
                if !g.tip.string.isEmpty { Label(g.tip.string, systemImage: "info.circle").font(.footnote) }
                ForEach(Array(g.steps.array.enumerated()), id: \.offset) { i, s in
                    HStack(alignment: .top) {
                        Text("\(i + 1).").bold().monospacedDigit()
                        md(s.string)
                    }
                }
                if let url = URL(string: g.url.string), !g.url.string.isEmpty { Link("Open \(g.name.string)", destination: url) }
                Text(p.note.string).font(.caption).foregroundStyle(.secondary)
            }
        }
    }
}

private struct TransferBucketRow: View {
    let b: J
    let now: J
    private var name: String { ["needs": "Needs", "wants": "Wants", "save": "Savings"][b.id] ?? b.id }
    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            HStack {
                Text("\(name) · \(b.pct.int)%").bold()
                Spacer()
                Text(Fmt.money(b.per_pay.int)).bold().monospacedDigit()
            }
            Text("\(Fmt.money(b.monthly.int)) a month" + (now.isNil ? "" : " · now \(now[b.id].int)%"))
                .font(.caption).foregroundStyle(.secondary)
            Text(b["where"].string).font(.caption).foregroundStyle(.secondary)
        }
    }
}
