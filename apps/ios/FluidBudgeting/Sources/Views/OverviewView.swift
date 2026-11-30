import SwiftUI

/// Home: what's left to spend, the four numbers that matter, and the next three steps.
/// Everything else is one tap away under Insights.
struct OverviewView: View {
    @EnvironmentObject var store: Store

    var body: some View {
        Query(cmd: "dashboard") { d in
            ScrollView {
                VStack(spacing: 14) {
                    glance(d)
                    LazyVGrid(columns: [GridItem(.flexible(), spacing: 12), GridItem(.flexible(), spacing: 12)], spacing: 12) {
                        if d.features.net_worth.bool {
                            tile("Net worth", Fmt.money(d.net_worth.net.int, compact: true),
                                 d.real_change.isNil ? "" : "\(Fmt.money(d.real_change.nominal.int, compact: true, sign: true)) this year",
                                 d.real_change.nominal.int >= 0 ? Color.green : Color.red)
                        }
                        tile("Cash on hand", Fmt.money(d.liquid.int, compact: true),
                             d.stats.runway_months.isNil ? "" : String(format: "Covers %.1f months", d.stats.runway_months.double), .secondary)
                        tile("Debts", Fmt.money(d.debts.isNil ? -d.net_worth.liabilities.int : d.debts.total.int, compact: true),
                             d.debts.monthly_interest.int > 0 ? "\(Fmt.money(d.debts.monthly_interest.int)) a month in interest" : "No interest charges",
                             d.debts.monthly_interest.int > 0 ? Color.red : Color.secondary)
                        if !d.score.isNil {
                            tile("Financial health", "\(d.score.int)/100", d.score.int >= 75 ? "Strong" : d.score.int >= 50 ? "Getting there" : "Needs attention",
                                 d.score.int >= 75 ? Color.green : d.score.int >= 50 ? Color.orange : Color.red)
                        }
                    }
                    let steps = d.suggestions.array.prefix(3)
                    if !steps.isEmpty {
                        Card(title: "Next steps") {
                            ForEach(Array(steps)) { s in
                                HStack(alignment: .firstTextBaseline, spacing: 10) {
                                    Circle().fill(s.priority.int == 1 ? Color.red : Color.orange).frame(width: 7, height: 7)
                                    Text(s.title.string).font(.subheadline)
                                    Spacer()
                                    if s.impact.int > 0 { Text("\(Fmt.money(s.impact.int, compact: true))/yr").font(.caption).foregroundStyle(.green) }
                                }
                            }
                            NavigationLink { InsightsView() } label: { Text("See all insights").font(.subheadline) }
                        }
                    }
                    Card(title: "Where your money went") {
                        let cats = d.month.by_category.array.prefix(5)
                        let top = max(1, cats.first?.amount.int ?? 1)
                        if cats.isEmpty { Text("Nothing yet this month").foregroundStyle(.secondary) }
                        ForEach(Array(cats)) { c in
                            VStack(alignment: .leading, spacing: 4) {
                                HStack {
                                    Text(c.name.string).font(.subheadline)
                                    Spacer()
                                    Money(minor: c.amount.int, compact: true).font(.subheadline.weight(.semibold))
                                }
                                GeometryReader { g in
                                    Capsule().fill(Color(hex: c.color.string)).frame(width: g.size.width * CGFloat(c.amount.int) / CGFloat(top))
                                }
                                .frame(height: 6)
                            }
                        }
                    }
                    if !d.upcoming.array.isEmpty {
                        Card(title: "Coming up") {
                            ForEach(Array(d.upcoming.array.prefix(4).enumerated()), id: \.offset) { _, r in
                                HStack {
                                    Text(Fmt.date(r.next.string)).font(.caption).foregroundStyle(.secondary).frame(width: 64, alignment: .leading)
                                    Text(r.name.string)
                                    Spacer()
                                    Money(minor: r.amount.int, compact: true)
                                }
                            }
                        }
                    }
                    let attention = d.budgets.array.filter { $0.over.bool || $0.spent.int > $0.pace.int }
                    if !d.budgets.array.isEmpty {
                        Card(title: "Budgets") {
                            if attention.isEmpty {
                                Label("All \(d.budgets.array.count) budgets on track", systemImage: "checkmark.circle").foregroundStyle(.green)
                            }
                            ForEach(Array(attention.prefix(4))) { BudgetBar(b: $0) }
                        }
                    }
                }
                .padding()
            }
            .refreshable { await store.runAuto(force: true) }
        }
        .navigationTitle("Home")
        .toolbar { ToolbarItem(placement: .topBarLeading) { HideAmountsButton() } }
    }

    private func glance(_ d: J) -> some View {
        let income = max(d.flow.income.int, d.month.income.int)
        let typical = max(1, d.stats.avg_monthly_spending.int)
        let monthEnd = monthBounds().1
        let billsDue = d.upcoming.array.filter { $0.next.string <= monthEnd }.reduce(Int64(0)) { $0 + $1.amount.int }
        let left = income - d.month.spent.int - billsDue
        let fast = d.stats.projected_month.int > typical * 11 / 10
        let (text, color): (String, Color) = income <= 0 ? ("Add income to see what's left", .secondary)
            : left < 0 ? ("You've spent more than you usually earn", .red)
            : fast ? ("Spending is ahead of your usual pace", .orange) : ("You're on track this month", .green)
        let cal = Calendar.current
        let dayShare = Double(cal.component(.day, from: Date())) / Double(cal.range(of: .day, in: .month, for: Date())?.count ?? 30)
        let spentShare = min(1, Double(d.month.spent.int) / Double(typical))
        return Card {
            Label(text, systemImage: color == .green ? "checkmark.circle.fill" : "exclamationmark.circle.fill")
                .font(.subheadline.weight(.semibold)).foregroundStyle(color)
            Text(income > 0 ? "Left to spend this month" : "Spent this month").font(.subheadline).foregroundStyle(.secondary)
            Money(minor: income > 0 ? left : d.month.spent.int).font(.system(size: 44, weight: .bold, design: .rounded))
            if income > 0 {
                Text(billsDue > 0 ? "After \(Fmt.money(billsDue)) in bills still due" : "No more bills due this month").font(.caption).foregroundStyle(.secondary)
            }
            VStack(alignment: .leading, spacing: 6) {
                Text("\(Fmt.money(d.month.spent.int, compact: true)) spent of a usual \(Fmt.money(typical, compact: true))").font(.caption).foregroundStyle(.secondary)
                GeometryReader { g in
                    ZStack(alignment: .leading) {
                        Capsule().fill(Color.secondary.opacity(0.15))
                        Capsule().fill(spentShare > dayShare + 0.1 ? Color.orange : Color.series1).frame(width: g.size.width * spentShare)
                        Rectangle().fill(Color.primary).frame(width: 2, height: 18).offset(x: g.size.width * dayShare - 1)
                    }
                }
                .frame(height: 10)
            }
            .padding(.top, 6)
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(Text("Spent \(Int(spentShare * 100)) percent of a usual month, \(Int(dayShare * 100)) percent of the month gone"))
        }
    }

    private func tile(_ label: String, _ value: String, _ sub: String, _ color: Color) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(label).font(.caption).foregroundStyle(.secondary)
            Text(store.hideAmounts && label != "Financial health" ? "•••••" : value).font(.title3.bold()).monospacedDigit().lineLimit(1).minimumScaleFactor(0.7)
            if !sub.isEmpty { Text(sub).font(.caption2).foregroundStyle(color).lineLimit(2) }
        }
        .padding(14)
        .frame(maxWidth: .infinity, minHeight: 96, alignment: .topLeading)
        .background(.background.secondary, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
    }
}
