import Charts
import SwiftUI

/// The home dashboard: everything the core's `dashboard` command knows, section by section.
/// Sections whose feature is turned off come back as null and are skipped.
struct OverviewView: View {
    @EnvironmentObject var store: Store

    var body: some View {
        Query(cmd: "dashboard") { d in
            ScrollView {
                VStack(spacing: 14) {
                    if !d.score.isNil { scoreCard(d) }
                    if d.features.net_worth.bool { hero(d) }
                    if d.conflicts.int > 0 {
                        Card {
                            Label("\(d.conflicts.int) edits from different devices need a look", systemImage: "arrow.triangle.merge")
                                .foregroundStyle(.orange)
                        }
                    }
                    if !d.suggestions.array.isEmpty { suggestions(d) }
                    monthCard(d)
                    flowCard(d)
                    if !d.income.take_home.isNil { taxCard(d) }
                    if !d.survivability.isNil { surviveCard(d) }
                    if !d.debts.isNil && !d.debts.debts.array.isEmpty { debtCard(d.debts) }
                    if !d.goals.isNil { goalsCard(d) }
                    if !d.standards.isNil { standardsCard(d) }
                    statsCard(d.stats)
                    if !d.tips.array.isEmpty { tipsCard(d) }
                    if !d.inflation.isNil { inflationCard(d) }
                    if !d.upcoming.isNil { upcoming(d) }
                    budgets(d)
                    biggest(d)
                }
                .padding()
            }
            .refreshable { await store.runAuto(force: true) }
        }
        .navigationTitle("Overview")
        .toolbar { ToolbarItem(placement: .topBarLeading) { HideAmountsButton() } }
    }

    private func tone(_ status: String) -> Color {
        switch status {
        case "met", "done", "on_track", "comfortable", "okay": .green
        case "close", "warn", "tight": .orange
        case "behind", "over", "short": .red
        default: .secondary
        }
    }

    private func scoreCard(_ d: J) -> some View {
        let s = d.score.int
        return Card(title: "Financial health") {
            HStack(alignment: .firstTextBaseline) {
                Text("\(s)").font(.system(size: 38, weight: .bold, design: .rounded)).foregroundStyle(s >= 75 ? Color.green : s >= 50 ? Color.orange : Color.red)
                Text("/ 100").foregroundStyle(.secondary)
            }
            ProgressView(value: Double(s) / 100)
            ForEach(d.standards.array.prefix(4)) { st in
                HStack {
                    Circle().fill(tone(st.status.string)).frame(width: 8, height: 8)
                    Text(st.name.string).font(.subheadline)
                    Spacer()
                    Text("\(Int(st.progress.double))%").font(.caption).foregroundStyle(.secondary)
                }
            }
        }
    }

    private func hero(_ d: J) -> some View {
        Card {
            HStack {
                Text("Net worth").font(.subheadline).foregroundStyle(.secondary)
                Spacer()
                if !d.real_change.isNil {
                    Text("\(Fmt.money(d.real_change.real.int, compact: true, sign: true)) after inflation")
                        .font(.caption).foregroundStyle(d.real_change.real.int >= 0 ? Color.green : Color.red)
                }
            }
            Money(minor: d.net_worth.net.int).font(.system(size: 38, weight: .bold, design: .rounded))
            HStack(spacing: 18) {
                stat("Assets", d.net_worth.assets.int)
                stat("Debts", d.net_worth.liabilities.int)
                stat("Cash", d.liquid.int)
            }
            let h = d.history.array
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

    private func row(_ label: String, _ value: String, color: Color = .primary) -> some View {
        HStack {
            Text(label).font(.subheadline)
            Spacer()
            Text(value).font(.subheadline).monospacedDigit().foregroundStyle(color)
        }
    }

    private func suggestions(_ d: J) -> some View {
        Card(title: "Suggestions for you") {
            ForEach(d.suggestions.array.prefix(6)) { s in
                VStack(alignment: .leading, spacing: 3) {
                    HStack(alignment: .top) {
                        Image(systemName: s.priority.int == 1 ? "exclamationmark.circle.fill" : "lightbulb").foregroundStyle(s.priority.int == 1 ? Color.red : Color.accentColor)
                        Text(s.title.string).font(.subheadline.weight(.semibold))
                    }
                    Text(s.detail.string).font(.caption).foregroundStyle(.secondary)
                    if s.impact.int > 0 { Text("\(Fmt.money(s.impact.int, compact: true)) a year").font(.caption.weight(.semibold)).foregroundStyle(.green) }
                }
                .padding(.vertical, 2)
            }
        }
    }

    private func monthCard(_ d: J) -> some View {
        Card(title: "This month") {
            Money(minor: d.month.spent.int).font(.title.bold())
            if !d.compare.isNil {
                DeltaRow(label: "vs same days last month", change: d.compare.month.spent, goodWhenDown: true)
                if d.compare.month_yoy.complete.bool {
                    DeltaRow(label: "vs same days last year", change: d.compare.month_yoy.spent, goodWhenDown: true)
                }
            }
            row("Income", Fmt.money(d.month.income.int), color: .green)
            row("Left", Fmt.money(d.month.net.int))
            row("On pace for", Fmt.money(d.stats.projected_month.int, compact: true))
            if d.month.random_count.int > 0 {
                Label(d.month.random_included.bool ? "\(d.month.random_count.int) random charges (\(Fmt.money(d.month.random.int, compact: true))) are counted" : "\(d.month.random_count.int) random charges are left out",
                      systemImage: "dice").font(.caption).foregroundStyle(.secondary)
            }
            ForEach(Array(d.insights.array.enumerated()), id: \.offset) { _, i in
                Label(i.text.string, systemImage: "lightbulb").font(.caption)
            }
        }
    }

    private func flowCard(_ d: J) -> some View {
        let f = d.flow
        let income = max(1, f.income.int)
        let needs = Double(f.needs.int) / Double(income) * 100
        let wants = Double(f.wants.int) / Double(income) * 100
        return Card(title: "Cash flow (\(f.months.int)-month average)") {
            row("Income", Fmt.money(f.income.int, compact: true))
            row("Spent", Fmt.money(f.spent.int, compact: true))
            row("Saved", Fmt.money(f.saved.int, compact: true), color: f.saved.int < 0 ? Color.red : Color.green)
            if f.income.int > 0 {
                Text("Needs \(Int(needs))% · Wants \(Int(wants))% · Saved \(Int(max(0, 100 - needs - wants)))%  (aim 50 / 30 / 20)")
                    .font(.caption).foregroundStyle(.secondary)
            }
        }
    }

    private func taxCard(_ d: J) -> some View {
        let th = d.income.take_home
        return Card(title: "Income and taxes") {
            HStack(alignment: .firstTextBaseline) {
                Money(minor: th.monthly.int).font(.title2.bold())
                Text("a month take-home").font(.caption).foregroundStyle(.secondary)
            }
            row("Gross pay", Fmt.money(th.gross.int, compact: true))
            row("Federal income tax", "−" + Fmt.money(th.federal.int, compact: true))
            row("Social Security and Medicare", "−" + Fmt.money(th.fica.int, compact: true))
            row("State income tax", th.state.int == 0 ? "None" : "−" + Fmt.money(th.state.int, compact: true))
            Text("Effective rate \(Fmt.percent(th.effective_rate.double)). Estimate only.").font(.caption).foregroundStyle(.secondary)
        }
    }

    private func surviveCard(_ d: J) -> some View {
        let sv = d.survivability
        return Card(title: "Can your salary cover it?") {
            Text(verdictText(sv.verdict.string)).font(.subheadline.weight(.semibold)).foregroundStyle(tone(sv.verdict.string))
            row("Average costs here", Fmt.money(sv.average.int, compact: true) + "/mo")
            row("Higher-end costs", Fmt.money(sv.high.int, compact: true) + "/mo")
            row("Left after average costs", Fmt.money(sv.left_average.int, compact: true, sign: true), color: sv.left_average.int < 0 ? Color.red : Color.green)
            row("Salary to live comfortably", Fmt.money(sv.needed_gross.int, compact: true))
            if !d.salary.occupation.string.isEmpty {
                Text("\(d.salary.occupation.string)s here usually earn about \(Fmt.money(d.salary.local_median.int, compact: true)).").font(.caption).foregroundStyle(.secondary)
            }
        }
    }

    private func debtCard(_ db: J) -> some View {
        Card(title: "Debts and cards") {
            Money(minor: db.total.int).font(.title2.bold()).foregroundStyle(.red)
            row("Interest a month", Fmt.money(db.monthly_interest.int))
            if !db.utilization.isNil { row("Card utilization", Fmt.percent(db.utilization.double), color: db.utilization.double > 30 ? Color.red : Color.primary) }
            if !db.payoff_months.isNil { row("Debt-free in", "\(db.payoff_months.int) months") }
            ForEach(db.debts.array.prefix(5)) { x in
                HStack {
                    VStack(alignment: .leading) {
                        Text(x.name.string).font(.subheadline)
                        Text("\(String(format: "%g", x.apr.double))% APR · min \(Fmt.money(x.min_payment.int))").font(.caption).foregroundStyle(.secondary)
                    }
                    Spacer()
                    Money(minor: x.balance.int)
                }
            }
        }
    }

    private func goalsCard(_ d: J) -> some View {
        Card(title: "Goals") {
            let goals = d.goals.array.filter { !$0.archived.bool }
            if goals.isEmpty { Text("No goals yet. Add one under More > Goals.").foregroundStyle(.secondary) }
            ForEach(goals.prefix(5)) { g in GoalRow(g: g) }
        }
    }

    private func standardsCard(_ d: J) -> some View {
        Card(title: "How you compare to the standards") {
            ForEach(d.standards.array) { s in
                VStack(alignment: .leading, spacing: 3) {
                    HStack {
                        Text(s.name.string).font(.subheadline)
                        Spacer()
                        Text(s.status.string.capitalized).font(.caption.weight(.semibold)).foregroundStyle(tone(s.status.string))
                    }
                    ProgressView(value: min(1, s.progress.double / 100)).tint(tone(s.status.string))
                    Text("\(s.rule.string) · \(s.detail.string)").font(.caption).foregroundStyle(.secondary)
                }
            }
        }
    }

    private func statsCard(_ s: J) -> some View {
        Card(title: "Key numbers") {
            row("Average income a month", Fmt.money(s.avg_monthly_income.int, compact: true))
            row("Average spending a month", Fmt.money(s.avg_monthly_spending.int, compact: true))
            row("Savings rate", Fmt.percent(s.savings_rate.double))
            row("Daily spending", Fmt.money(s.daily_spend.int))
            if !s.runway_months.isNil { row("Runway", String(format: "%.1f months", s.runway_months.double)) }
            row("Fixed costs share", Fmt.percent(s.fixed_share.double))
            row("Income stability", Fmt.percent(s.income_stability.double))
            row("Financial independence (25×)", "\(Fmt.money(s.fi_number.int, compact: true)) (\(Fmt.percent(s.fi_progress.double)))")
        }
    }

    private func tipsCard(_ d: J) -> some View {
        Card(title: "Ways to save on your biggest costs") {
            ForEach(d.tips.array.prefix(5)) { tip in
                VStack(alignment: .leading, spacing: 3) {
                    Text(tip.title.string).font(.subheadline.weight(.semibold))
                    Text(tip.detail.string).font(.caption).foregroundStyle(.secondary)
                    HStack {
                        if tip.saves.int > 0 { Text("Up to \(Fmt.money(tip.saves.int, compact: true))/yr").font(.caption.weight(.semibold)).foregroundStyle(.green) }
                        Spacer()
                        if let url = URL(string: tip.url.string), !tip.url.string.isEmpty { Link("Learn more", destination: url).font(.caption) }
                        Button("Hide") { store.call("dismiss_tip", ["id": tip.id]) }.font(.caption)
                    }
                }
                .padding(.vertical, 2)
            }
        }
    }

    private func inflationCard(_ d: J) -> some View {
        let i = d.inflation
        return Card(title: "Inflation where you live") {
            Text("\(i.name.string) · 12 months to \(i.month.string)").font(.caption).foregroundStyle(.secondary)
            row("All items", Fmt.percent(i.all.double))
            row("Food", Fmt.percent(i.food.double))
            row("Housing", Fmt.percent(i.shelter.double))
            row("Energy", Fmt.percent(i.energy.double))
            if d.benefits_count.int > 0 {
                Label("\(d.benefits_count.int) benefits you may qualify for: see More > Economy", systemImage: "gift").font(.caption)
            }
        }
    }

    private func upcoming(_ d: J) -> some View {
        Card(title: "Upcoming bills") {
            if d.upcoming.array.isEmpty { Text("Nothing found yet").foregroundStyle(.secondary) }
            ForEach(Array(d.upcoming.array.prefix(7).enumerated()), id: \.offset) { _, r in
                HStack {
                    VStack(alignment: .leading) {
                        Text(r.name.string)
                        Text("Next \(Fmt.date(r.next.string))").font(.caption).foregroundStyle(.secondary)
                    }
                    Spacer()
                    Money(minor: r.amount.int)
                }
            }
        }
    }

    private func biggest(_ d: J) -> some View {
        Card(title: "Biggest payments") {
            ForEach(d.month.biggest.array.prefix(5)) { TxnRow(t: $0) }
            if d.month.biggest.array.isEmpty { Text("Nothing yet this month").foregroundStyle(.secondary) }
        }
    }

    private func budgets(_ d: J) -> some View {
        Card(title: "Budgets") {
            if d.budgets.array.isEmpty { Text("No budgets yet").foregroundStyle(.secondary) }
            ForEach(d.budgets.array.prefix(5)) { BudgetBar(b: $0) }
        }
    }
}

func verdictText(_ v: String) -> String {
    switch v {
    case "comfortable": "Comfortable"
    case "okay": "Okay"
    case "tight": "Tight"
    default: "Not enough"
    }
}

/// "+$120 (+8%)" with color: green when the change is good.
struct DeltaRow: View {
    let label: String
    let change: J
    var goodWhenDown = false
    var body: some View {
        let diff = change.diff.int
        let good = diff == 0 ? nil : (goodWhenDown ? diff < 0 : diff > 0)
        HStack {
            Text(label).font(.caption).foregroundStyle(.secondary)
            Spacer()
            Text(Fmt.money(diff, compact: true, sign: true) + (change.pct.isNil ? "" : " (\(String(format: "%+.1f", change.pct.double))%)"))
                .font(.caption.weight(.semibold)).monospacedDigit()
                .foregroundStyle(good == nil ? Color.secondary : (good! ? Color.green : Color.red))
        }
    }
}

struct GoalRow: View {
    let g: J
    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            HStack {
                Text(g.name.string).font(.subheadline)
                Spacer()
                Text(g.status.string.replacingOccurrences(of: "_", with: " ").capitalized).font(.caption.weight(.semibold))
                    .foregroundStyle(["behind", "over"].contains(g.status.string) ? Color.red : Color.green)
            }
            ProgressView(value: min(1, g.progress.double / 100))
            Text(g.detail.string).font(.caption).foregroundStyle(.secondary)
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
