import Charts
import SwiftUI

struct OverviewView: View {
    @EnvironmentObject var store: Store

    var body: some View {
        Query(cmd: "overview") { o in
            ScrollView {
                VStack(spacing: 14) {
                    hero(o)
                    if o.conflicts.int > 0 {
                        Card {
                            Label("\(o.conflicts.int) edits from different devices need a look", systemImage: "arrow.triangle.merge")
                                .foregroundStyle(.orange)
                        }
                    }
                    if !o.insights.array.isEmpty {
                        Card(title: "Highlights") {
                            ForEach(Array(o.insights.array.enumerated()), id: \.offset) { _, i in
                                Label(i.text.string, systemImage: "lightbulb").font(.subheadline)
                            }
                        }
                    }
                    monthCard(o)
                    biggest(o)
                    budgets(o)
                    recurring(o)
                }
                .padding()
            }
            .refreshable { await store.runAuto(force: true) }
        }
        .navigationTitle("Overview")
        .toolbar { ToolbarItem(placement: .topBarLeading) { HideAmountsButton() } }
    }

    private func hero(_ o: J) -> some View {
        Card {
            Text("Net worth").font(.subheadline).foregroundStyle(.secondary)
            Money(minor: o.net_worth.net.int).font(.system(size: 38, weight: .bold, design: .rounded))
            HStack(spacing: 18) {
                stat("Assets", o.net_worth.assets.int)
                stat("Debts", o.net_worth.liabilities.int)
                stat("Investments", o.net_worth.investments.int)
            }
            let h = o.history.array
            if h.count > 1 {
                Chart(h) { p in
                    AreaMark(x: .value("Date", isoDate(p.id)), y: .value("Net worth", Double(p.assets.int + p.liabilities.int) / 100))
                        .foregroundStyle(Color.series1.opacity(0.15))
                    LineMark(x: .value("Date", isoDate(p.id)), y: .value("Net worth", Double(p.assets.int + p.liabilities.int) / 100))
                        .foregroundStyle(Color.series1)
                        .lineStyle(StrokeStyle(lineWidth: 2))
                }
                .chartXAxis(.hidden)
                .chartYAxis { AxisMarks(position: .trailing) { _ in AxisGridLine().foregroundStyle(.quaternary); AxisValueLabel() } }
                .frame(height: 120)
                .opacity(store.hideAmounts ? 0 : 1)
            }
        }
    }

    private func stat(_ label: String, _ v: Int64) -> some View {
        VStack(alignment: .leading) {
            Text(label).font(.caption).foregroundStyle(.secondary)
            Money(minor: v, compact: true).font(.subheadline.weight(.semibold))
        }
    }

    private func monthCard(_ o: J) -> some View {
        Card(title: "This month") {
            HStack {
                VStack(alignment: .leading) {
                    Text("Spent").font(.caption).foregroundStyle(.secondary)
                    Money(minor: o.month.spent.int).font(.title2.bold())
                    let prev = o.prev_to_date_spent.int
                    if prev > 0 {
                        let d = o.month.spent.int - prev
                        Text("\(Fmt.money(abs(d))) \(d > 0 ? "more" : "less") than last month so far")
                            .font(.caption).foregroundStyle(.secondary)
                    }
                }
                Spacer()
                VStack(alignment: .trailing) {
                    Text("Income").font(.caption).foregroundStyle(.secondary)
                    Money(minor: o.month.income.int).font(.title3)
                }
            }
            ForEach(o.month.by_category.array.prefix(6)) { c in
                HStack {
                    Dot(hex: c.color.string)
                    Text(c.name.string).font(.subheadline)
                    Spacer()
                    Money(minor: c.amount.int).font(.subheadline)
                }
            }
        }
    }

    private func biggest(_ o: J) -> some View {
        Card(title: "Biggest payments") {
            ForEach(o.month.biggest.array.prefix(5)) { TxnRow(t: $0) }
            if o.month.biggest.array.isEmpty { Text("Nothing yet this month").foregroundStyle(.secondary) }
        }
    }

    private func budgets(_ o: J) -> some View {
        Card(title: "Budgets") {
            if o.budgets.array.isEmpty { Text("No budgets yet").foregroundStyle(.secondary) }
            ForEach(o.budgets.array.prefix(5)) { BudgetBar(b: $0) }
        }
    }

    private func recurring(_ o: J) -> some View {
        Card(title: "Recurring") {
            if o.recurring.array.isEmpty { Text("Nothing found yet").foregroundStyle(.secondary) }
            ForEach(Array(o.recurring.array.prefix(6).enumerated()), id: \.offset) { _, r in
                HStack {
                    VStack(alignment: .leading) {
                        Text(r.name.string)
                        Text(r.next.string.isEmpty ? "Every \(r.every_days.int) days" : "Next \(Fmt.date(r.next.string))").font(.caption).foregroundStyle(.secondary)
                    }
                    Spacer()
                    Money(minor: r.amount.int)
                }
            }
        }
    }
}

struct BudgetBar: View {
    let b: J
    var body: some View {
        let limit = max(1, b.limit.int + b.carried.int)
        let frac = min(1.0, Double(b.spent.int) / Double(limit))
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(b.name.string).font(.subheadline)
                Spacer()
                Text("\(Fmt.money(b.spent.int)) of \(Fmt.money(limit))").font(.caption).monospacedDigit().foregroundStyle(.secondary)
            }
            ProgressView(value: frac)
                .tint(b.over.bool ? .red : (b.spent.int > b.pace.int ? .orange : Color.series1))
            if b.over.bool {
                Label("Over by \(Fmt.money(-b.remaining.int))", systemImage: "exclamationmark.circle").font(.caption).foregroundStyle(.red)
            }
        }
    }
}
