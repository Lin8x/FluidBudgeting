import SwiftUI

/// Inflation, the salary check, future prices and benefits.
struct EconomyView: View {
    @EnvironmentObject var store: Store
    @State private var salary = ""

    private var args: [String: Any] {
        let s = Int64((Double(salary.filter { "0123456789.".contains($0) }) ?? 0) * 100)
        return s > 0 ? ["salary": s] : [:]
    }

    var body: some View {
        Query(cmd: "economy", args: args) { e in
            List {
                SwiftUI.Section {
                    TextField("Try a salary, e.g. 55000", text: $salary).keyboardType(.numberPad)
                    if e.profile.state.string.isEmpty {
                        NavigationLink { ProfileSettings() } label: { Label("Add your state and household for local numbers", systemImage: "person.crop.circle") }
                    }
                }
                if !e.survivability.isNil {
                    let sv = e.survivability
                    SwiftUI.Section {
                        LabeledContent("Verdict", value: verdictText(sv.verdict.string))
                        LabeledContent("Take-home a month", value: Fmt.money(sv.take_home.monthly.int))
                        ForEach(Array(sv.lines.array.enumerated()), id: \.offset) { _, l in
                            LabeledContent(l.name.string, value: "\(Fmt.money(l.average.int)) – \(Fmt.money(l.high.int))")
                        }
                        LabeledContent("Total a month", value: "\(Fmt.money(sv.average.int)) – \(Fmt.money(sv.high.int))")
                        LabeledContent("Left over (average)", value: Fmt.money(sv.left_average.int, sign: true))
                        LabeledContent("Salary to live comfortably", value: Fmt.money(sv.needed_gross.int, compact: true))
                    } header: { Text("Is \(Fmt.money(sv.gross.int, compact: true)) enough?") } footer: {
                        Text("Average and higher-end monthly costs for your household, from BLS, HUD and USDA figures for your area.")
                    }
                }
                if !e.salary.occupation.string.isEmpty {
                    SwiftUI.Section("Salary check") {
                        LabeledContent(e.salary.occupation.string, value: Fmt.money(e.salary.local_median.int, compact: true))
                        LabeledContent("Typical range", value: "\(Fmt.money(e.salary.low.int, compact: true)) – \(Fmt.money(e.salary.high.int, compact: true))")
                        LabeledContent("U.S. median", value: Fmt.money(e.salary.us_median.int, compact: true))
                    }
                }
                SwiftUI.Section {
                    ForEach(e.inflation.areas.array) { a in
                        LabeledContent(a.name.string, value: "\(Fmt.percent(a.all.double)) · food \(Fmt.percent(a.food.double)) · housing \(Fmt.percent(a.shelter.double))")
                    }
                } header: { Text("Inflation, 12 months to \(e.inflation.as_of.string)") } footer: { Text(e.inflation.note.string) }
                SwiftUI.Section("U.S. prices by category") {
                    ForEach(e.inflation.us_detail.array) { c in LabeledContent(c.name.string, value: Fmt.percent(c.pct.double)) }
                }
                SwiftUI.Section {
                    ForEach(e.projections.prices.array) { p in
                        LabeledContent(p.name.string, value: "\(Fmt.money(p.now.int)) → \(Fmt.money(p.later[2].amount.int)) in 10 yrs")
                    }
                    ForEach(Array(e.projections.dollar.array.enumerated()), id: \.offset) { _, x in
                        LabeledContent("A dollar in \(x.years.int) years", value: "\(x.value.int)¢")
                    }
                } header: { Text("Future prices") } footer: { Text("Using your inflation assumptions (overall \(Fmt.percent(e.projections.assumptions.all.double)) a year). Change them in the web or desktop app.") }
                SwiftUI.Section {
                    if e.benefits.array.isEmpty { Text("Add your state, household and income to see programs.").foregroundStyle(.secondary) }
                    ForEach(e.benefits.array) { b in
                        VStack(alignment: .leading, spacing: 3) {
                            HStack {
                                Text(b.name.string).font(.subheadline.weight(.semibold))
                                Spacer()
                                Text(b.fit.string == "likely" ? "Likely" : "Maybe").font(.caption).foregroundStyle(b.fit.string == "likely" ? Color.green : Color.secondary)
                            }
                            Text(b.what.string).font(.caption)
                            Text(b.why.string).font(.caption).foregroundStyle(.secondary)
                            if let url = URL(string: b.url.string) { Link("Apply or learn more", destination: url).font(.caption) }
                        }
                    }
                } header: { Text("Benefits you may qualify for") } footer: { Text("Programs set their own rules. Check the official site before you apply.") }
            }
        }
        .navigationTitle("Economy")
    }
}
