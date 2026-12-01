import SwiftUI

/// A starting portfolio from your profile: the order to save in, a mix of low-cost index
/// funds and where steady investing could lead. General education, not advice.
struct PortfolioView: View {
    @EnvironmentObject var store: Store
    @State private var horizon = 0

    private let colors: [String: Color] = ["us_stock": .series1, "intl_stock": .series2, "bond": .purple, "cash": .gray]

    private var args: [String: Any] { horizon > 0 ? ["horizon": horizon] : [:] }

    var body: some View {
        Query(cmd: "portfolio_plan", args: args) { p in
            List {
                controls(p)
                mixSection(p)
                stepsSection(p)
                projectionSection(p)
            }
        }
        .navigationTitle("Portfolio plan")
    }

    private func fundList(_ m: J) -> String {
        m.funds.array.map { f -> String in f.symbol.string + " (" + f.expense_ratio.double.formatted() + "%)" }.joined(separator: " · ")
    }

    @ViewBuilder private func controls(_ p: J) -> some View {
        SwiftUI.Section {
            Picker("Risk", selection: Binding(get: { p.risk.string }, set: { store.setSetting("risk_profile", $0) })) {
                ForEach(p.risks.array) { r in Text(r.name.string).tag(r.id) }
            }
            .pickerStyle(.segmented)
            Picker("When you'll need the money", selection: $horizon) {
                Text("Retirement").tag(0)
                ForEach([2, 5, 10, 20], id: \.self) { Text("In \($0) years").tag($0) }
            }
            md(p.headline.string)
            if !p.age_known.bool {
                NavigationLink { ProfileSettings() } label: { Text("Using age 35 until you add your age").font(.footnote) }
            }
        }
    }

    @ViewBuilder private func mixSection(_ p: J) -> some View {
        SwiftUI.Section("Suggested mix") {
            GeometryReader { geo in
                HStack(spacing: 2) {
                    ForEach(Array(p.mix.array.enumerated()), id: \.offset) { _, m in
                        RoundedRectangle(cornerRadius: 3).fill(colors[m.asset.string] ?? .gray)
                            .frame(width: max(4, (geo.size.width - 6) * m.pct.double / 100), height: 12)
                    }
                }
            }
            .frame(height: 12)
            .accessibilityHidden(true)
            ForEach(Array(p.mix.array.enumerated()), id: \.offset) { _, m in
                HStack(alignment: .top) {
                    Circle().fill(colors[m.asset.string] ?? .gray).frame(width: 9, height: 9).padding(.top, 6)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(m.name.string).bold()
                        Text(fundList(m))
                            .font(.caption).foregroundStyle(.secondary)
                    }
                    Spacer()
                    VStack(alignment: .trailing) {
                        Text("\(m.pct.int)%").bold().monospacedDigit()
                        if p.monthly.int > 0 { Text(Fmt.money(m.monthly.int) + "/mo").font(.caption).foregroundStyle(.secondary) }
                    }
                }
            }
            Text("Prefer one fund? Look for \(p.target_date.name.string). It holds a similar mix and shifts it for you over time.")
                .font(.footnote).foregroundStyle(.secondary)
        }
    }

    @ViewBuilder private func stepsSection(_ p: J) -> some View {
        SwiftUI.Section("Order to save in") {
            ForEach(p.steps.array) { s in
                HStack(alignment: .top, spacing: 10) {
                    Image(systemName: s.done.isNil ? "circle" : (s.done.bool ? "checkmark.circle.fill" : "exclamationmark.circle.fill"))
                        .foregroundStyle(s.done.isNil ? Color.secondary : (s.done.bool ? Color.good : Color.bad))
                    VStack(alignment: .leading, spacing: 2) {
                        Text(s.title.string).bold()
                        md(s.detail.string).font(.subheadline).foregroundStyle(.secondary)
                    }
                }
            }
        }
    }

    @ViewBuilder private func projectionSection(_ p: J) -> some View {
        SwiftUI.Section {
            ForEach(Array(p.projection.array.enumerated()), id: \.offset) { _, x in
                LabeledContent("In \(x.years.int) years (age \(x.age.int))") { Money(minor: x.value.int, compact: true) }
            }
        } header: {
            Text("Where steady investing could lead")
        } footer: {
            Text("\(p.expected_return.double.formatted())% a year after inflation, adding \(Fmt.money(p.monthly.int)) a month, in today's dollars. \(p.disclaimer.string)")
        }
    }
}
