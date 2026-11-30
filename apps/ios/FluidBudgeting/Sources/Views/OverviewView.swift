import Charts
import SwiftUI

/// Home: what's left to spend, the four numbers that matter, and the next three steps.
/// Everything else is one tap away under Insights.
struct OverviewView: View {
    @EnvironmentObject var store: Store
    @State private var period = "month"

    var body: some View {
        ScrollView {
            VStack(spacing: 14) {
                Picker("Compare", selection: Binding(get: { period }, set: { period = $0; store.setSetting("compare_period", $0) })) {
                    Text("Month").tag("month")
                    Text("Year ago").tag("month_yoy")
                    Text("30 days").tag("30d")
                    Text("3 mo").tag("3m")
                    Text("Year").tag("ytd")
                }
                .pickerStyle(.segmented)
                Query(cmd: "compare", args: ["period": period]) { c in StoryCard(c: c, period: period) }
                Query(cmd: "pace", args: ["period": period]) { p in PaceCard(p: p, period: period) }
                Query(cmd: "compare", args: ["period": period]) { c in ChangesCard(c: c) }
                Query(cmd: "dashboard") { d in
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
                }
            }
            .padding()
        }
        .refreshable { await store.runAuto(force: true) }
        .onAppear { let p = store.settings["compare_period"].string; if !p.isEmpty { period = p } }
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
        return Card {
            Label(text, systemImage: color == .green ? "checkmark.circle.fill" : "exclamationmark.circle.fill")
                .font(.subheadline.weight(.semibold)).foregroundStyle(color)
            Text(income > 0 ? "Left to spend this month" : "Spent this month").font(.subheadline).foregroundStyle(.secondary)
            Money(minor: income > 0 ? left : d.month.spent.int).font(.system(size: 44, weight: .bold, design: .rounded))
            if income > 0 {
                Text(billsDue > 0 ? "After \(Fmt.money(billsDue)) in bills still due" : "No more bills due this month").font(.caption).foregroundStyle(.secondary)
            }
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

func periodThen(_ p: String) -> String {
    switch p {
    case "month_yoy": "the same days last year"
    case "30d": "the 30 days before"
    case "3m": "the 3 months before"
    case "ytd": "this time last year"
    default: "the same days last month"
    }
}

func periodWhen(_ p: String) -> String {
    switch p {
    case "30d": "in the last 30 days"
    case "3m": "in the last 3 months"
    case "ytd": "so far this year"
    default: "so far this month"
    }
}

/// The month's story in one sentence, plus the biggest jump and drop.
struct StoryCard: View {
    let c: J
    let period: String
    var body: some View {
        let s = c.spent
        let comparable = c.complete.bool && s.then.int > 0
        let cats = c.categories.array
        let up = cats.filter { $0.change.diff.int > 0 }.max { $0.change.diff.int < $1.change.diff.int }
        let down = cats.filter { $0.change.diff.int < 0 }.min { $0.change.diff.int < $1.change.diff.int }
        let pct = abs(s.pct.double)
        Card {
            Text("You've spent \(Fmt.money(s.now.int)) \(periodWhen(period)).").font(.title3.weight(.semibold))
            if comparable {
                Text(pct < 5 ? "About the same as \(periodThen(period))." : "\(Fmt.money(abs(s.diff.int))) (\(Int(pct))%) \(s.diff.int > 0 ? "more" : "less") than \(periodThen(period)).")
                    .font(.headline).foregroundStyle(pct < 5 ? Color.secondary : (s.diff.int > 0 ? Color.red : Color.green))
                if let up { Label("Biggest jump: \(up.name.string), up \(Fmt.money(up.change.diff.int))", systemImage: "arrow.up").font(.subheadline).foregroundStyle(.secondary) }
                if let down { Label("Biggest drop: \(down.name.string), down \(Fmt.money(-down.change.diff.int))", systemImage: "arrow.down").font(.subheadline).foregroundStyle(.secondary) }
            } else {
                Text("Not enough history yet to compare with \(periodThen(period)).").font(.subheadline).foregroundStyle(.secondary)
            }
        }
    }
}

/// Running total of spending, this period (solid) vs the comparison (dashed). Drag to read a day;
/// tap Expand for a full-screen chart and table.
struct PaceCard: View {
    let p: J
    let period: String
    @State private var expanded = false

    var body: some View {
        Card {
            HStack {
                Text("Spending, day by day").font(.headline)
                Spacer()
                Button { expanded = true } label: { Image(systemName: "arrow.up.left.and.arrow.down.right") }
                    .accessibilityLabel(Text("Expand chart"))
            }
            PaceChartView(p: p, height: 190)
        }
        .sheet(isPresented: $expanded) {
            NavigationStack {
                ScrollView {
                    VStack(alignment: .leading, spacing: 16) {
                        PaceChartView(p: p, height: 380)
                        Text("Each line adds up spending day by day. When the solid line is above the dashed one, you're spending faster than \(periodThen(period)).")
                            .font(.footnote).foregroundStyle(.secondary)
                        ForEach(p.now.array, id: \.i.int) { x in
                            HStack {
                                Text("Day \(x.i.int) · \(Fmt.date(x.date.string))")
                                Spacer()
                                Text(Fmt.money(x.total.int)).monospacedDigit()
                            }
                            .font(.subheadline)
                        }
                    }
                    .padding()
                }
                .navigationTitle("Spending, day by day")
                .toolbar { Button("Done") { expanded = false } }
            }
        }
    }
}

struct PaceChartView: View {
    let p: J
    let height: CGFloat
    @State private var selected: Int?

    var body: some View {
        let now = p.now.array
        let then = p.then.array
        Chart {
            ForEach(then, id: \.i.int) { x in
                LineMark(x: .value("Day", Int(x.i.int)), y: .value("Total", Double(x.total.int) / 100), series: .value("Period", "Before"))
                    .foregroundStyle(Color.secondary)
                    .lineStyle(StrokeStyle(lineWidth: 2, dash: [5, 4]))
            }
            ForEach(now, id: \.i.int) { x in
                LineMark(x: .value("Day", Int(x.i.int)), y: .value("Total", Double(x.total.int) / 100), series: .value("Period", "Now"))
                    .foregroundStyle(Color.series1)
                    .lineStyle(StrokeStyle(lineWidth: 2.5))
            }
            if let selected {
                RuleMark(x: .value("Day", selected))
                    .foregroundStyle(Color.secondary.opacity(0.4))
                    .annotation(position: .top, overflowResolution: .init(x: .fit, y: .disabled)) {
                        let a = now.first { Int($0.i.int) == selected }
                        let b = then.first { Int($0.i.int) == selected }
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Day \(selected)").font(.caption2).foregroundStyle(.secondary)
                            if let a { Text("Now \(Fmt.money(a.total.int))").font(.caption.weight(.semibold)) }
                            if let b { Text("Before \(Fmt.money(b.total.int))").font(.caption) }
                        }
                        .padding(6)
                        .background(.background, in: RoundedRectangle(cornerRadius: 8))
                        .shadow(radius: 2)
                    }
            }
        }
        .chartXSelection(value: $selected)
        .chartYAxis { AxisMarks(position: .leading) { _ in AxisGridLine().foregroundStyle(.quaternary); AxisValueLabel() } }
        .frame(height: height)
        .opacity(Fmt.hidden ? 0 : 1)
        HStack(spacing: 14) {
            Label("Now", systemImage: "line.diagonal").foregroundStyle(Color.series1)
            Label("Before", systemImage: "line.diagonal").foregroundStyle(.secondary)
        }
        .font(.caption)
    }
}

/// What changed, by category. Tap one to see the detail and set a limit.
struct ChangesCard: View {
    @EnvironmentObject var store: Store
    let c: J
    @State private var all = false

    var body: some View {
        let rows = c.categories.array.filter { $0.change.now.int != 0 || $0.change.then.int != 0 }
        Card(title: "What changed") {
            ForEach(Array((all ? rows : Array(rows.prefix(6))).enumerated()), id: \.offset) { _, r in
                DisclosureGroup {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("You spent \(Fmt.money(r.change.now.int)) on \(r.name.string), compared with \(Fmt.money(r.change.then.int)) before.")
                            .font(.subheadline).foregroundStyle(.secondary)
                        if r.change.diff.int > 0 && r.change.then.int > 0 {
                            Button("Set a monthly limit at \(Fmt.money(r.change.then.int))") {
                                store.call("put", ["kind": "budget", "value": ["category": r.category.string, "amount": max(1000, r.change.then.int / 1000 * 1000), "rollover": false] as [String: Any]])
                                store.show("Budget set")
                            }
                            .buttonStyle(.borderedProminent)
                        }
                    }
                    .padding(.vertical, 4)
                } label: {
                    HStack {
                        Dot(hex: r.color.string)
                        Text(r.name.string)
                        Spacer()
                        Money(minor: r.change.now.int, compact: true)
                        Text(r.change.diff.int == 0 ? "" : "\(r.change.diff.int > 0 ? "▲" : "▼") \(Fmt.money(abs(r.change.diff.int), compact: true))")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(r.change.diff.int > 0 ? Color.red : Color.green)
                            .frame(minWidth: 64, alignment: .trailing)
                    }
                }
            }
            if rows.count > 6 { Button(all ? "Show less" : "Show \(rows.count - 6) more") { all.toggle() }.font(.subheadline) }
        }
    }
}
