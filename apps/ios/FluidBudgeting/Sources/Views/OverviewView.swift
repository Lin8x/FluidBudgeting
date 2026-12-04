import Charts
import SwiftUI

/// Home is a brief, read top to bottom: ask anything, then spending against a comparable period
/// (the purchases behind the change and what's still pending), how net worth moved and why, and
/// dated things to do. Each section opens into more detail.
struct OverviewView: View {
    @EnvironmentObject var store: Store
    @State private var period = "month"

    var body: some View {
        ScrollView {
            VStack(spacing: 14) {
                if store.settings["sample_data"].bool { SampleBanner() }
                Picker("Compare", selection: Binding(get: { period }, set: { period = $0; store.setSetting("compare_period", $0) })) {
                    Text("Month").tag("month")
                    Text("Year ago").tag("month_yoy")
                    Text("30 days").tag("30d")
                    Text("3 mo").tag("3m")
                    Text("Year").tag("ytd")
                }
                .pickerStyle(.segmented)
                Query(cmd: "brief", args: ["period": period]) { b in
                    VStack(spacing: 14) {
                        AskCard(suggestions: b.questions.array.map(\.string))
                        SpendingBrief(s: b.spending)
                        Query(cmd: "pace", args: ["period": period]) { p in PaceCard(p: p, period: period) }
                        NetWorthBrief(n: b.net_worth)
                        ActionsBrief(actions: b.actions.array)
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
}

/// A core sentence with **bold** numbers and tone spans: `[[+text]]` is good news (green) and
/// `[[-text]]` is bad news (red). Amounts are masked when hidden.
func md(_ s: String) -> Text {
    var t = s
    if Fmt.hidden { t = t.replacingOccurrences(of: #"[−-]?\$[\d,]+(\.\d+)?"#, with: "•••••", options: .regularExpression) }
    var out = AttributedString()
    var rest = Substring(t)
    func piece(_ x: Substring, _ color: Color?) {
        var a = (try? AttributedString(markdown: String(x), options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace))) ?? AttributedString(String(x))
        if let color { a.foregroundColor = color }
        out += a
    }
    while let open = rest.range(of: "[["), rest[open.upperBound...].first == "+" || rest[open.upperBound...].first == "-",
          let close = rest[open.upperBound...].range(of: "]]") {
        piece(rest[..<open.lowerBound], nil)
        let sign = rest[open.upperBound]
        piece(rest[rest.index(after: open.upperBound)..<close.lowerBound], sign == "+" ? Color.good : Color.bad)
        rest = rest[close.upperBound...]
    }
    piece(rest, nil)
    return Text(out)
}

/// Shown on Home while the vault still holds the made-up sample data.
struct SampleBanner: View {
    @EnvironmentObject var store: Store
    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: "info.circle").foregroundStyle(.orange)
            VStack(alignment: .leading, spacing: 6) {
                Text("You're looking at sample data.").font(.subheadline.weight(.semibold))
                Text("Every number here is made up. Your About you details carry over when you start your own.")
                    .font(.footnote).foregroundStyle(.secondary)
                Button("Start my own budget") { store.startFresh() }
                    .buttonStyle(.borderedProminent).controlSize(.small)
            }
            Spacer(minLength: 0)
        }
        .padding(12)
        .background(Color.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 12))
        .overlay(RoundedRectangle(cornerRadius: 12).stroke(Color.orange.opacity(0.35)))
        .accessibilityElement(children: .contain)
    }
}

func signedMoney(_ v: Int64) -> String {
    v == 0 ? "—" : (v > 0 ? "+" : "−") + Fmt.money(abs(v))
}

struct ChangeText: View {
    let v: Int64
    var body: some View {
        HStack(spacing: 3) {
            if v != 0 { Image(systemName: v > 0 ? "arrowtriangle.up.fill" : "arrowtriangle.down.fill").font(.system(size: 8)).foregroundStyle(v > 0 ? Color.orange : Color.series1) }
            Text(signedMoney(v)).monospacedDigit()
        }
    }
}

struct AskCard: View {
    @EnvironmentObject var store: Store
    let suggestions: [String]
    @State private var q = ""
    @State private var answer = J(nil)

    func ask(_ text: String) {
        let t = text.trimmingCharacters(in: .whitespaces)
        guard !t.isEmpty else { return }
        answer = store.call("ask", ["q": t])
        q = ""
    }

    var body: some View {
        Card {
            HStack {
                Image(systemName: "questionmark.bubble").foregroundStyle(.secondary)
                TextField("Ask anything about your money", text: $q).submitLabel(.send).onSubmit { ask(q) }
                if !q.isEmpty { Button("Ask") { ask(q) }.buttonStyle(.borderedProminent).controlSize(.small) }
            }
            if !answer.isNil {
                VStack(alignment: .leading, spacing: 8) {
                    HStack {
                        Text(answer.question.string).font(.subheadline.weight(.semibold)).foregroundStyle(.secondary)
                        Spacer()
                        Button { answer = J(nil) } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(.secondary) }
                    }
                    md(answer.answer.string).font(.subheadline)
                    let rows = answer.table.rows.array
                    if !rows.isEmpty {
                        Grid(alignment: .leading, horizontalSpacing: 10, verticalSpacing: 6) {
                            GridRow { ForEach(Array(answer.table.columns.array.enumerated()), id: \.offset) { i, c in Text(c.string).font(.caption.weight(.semibold)).foregroundStyle(.secondary).gridColumnAlignment(i == 0 ? .leading : .trailing) } }
                            ForEach(Array(rows.prefix(10).enumerated()), id: \.offset) { _, r in
                                GridRow { ForEach(Array(r.array.enumerated()), id: \.offset) { i, c in Text(Fmt.hidden && i > 0 && c.string.contains("$") ? "•••••" : c.string).font(.caption).monospacedDigit() } }
                            }
                        }
                    }
                    ForEach(Array(answer.items.array.prefix(6).enumerated()), id: \.offset) { _, x in
                        HStack {
                            Text(x.name.isNil ? x.vendor.string : x.name.string).font(.caption.weight(.semibold))
                            Text(x.when.string).font(.caption).foregroundStyle(.secondary)
                            Spacer()
                            Text(Fmt.money(x.amount.int)).font(.caption).monospacedDigit()
                        }
                    }
                }
                .padding(.top, 4)
            }
            ScrollView(.horizontal, showsIndicators: false) {
                HStack {
                    ForEach(answer.isNil ? suggestions : answer.followups.array.map(\.string), id: \.self) { s in
                        Button(s) { ask(s) }.buttonStyle(.bordered).controlSize(.small)
                    }
                }
            }
        }
    }
}

struct SpendingBrief: View {
    let s: J
    @State private var all = false
    @State private var showPending = false

    var body: some View {
        let cats = s.categories.array.filter { $0.now.int > 0 || $0.then.int > 0 }
        let bar = s.categories.array.filter { $0.now.int > 0 }
        let total = max(1, bar.reduce(Int64(0)) { $0 + $1.now.int })
        Card {
            HStack(alignment: .firstTextBaseline) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("SPENDING").font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                    Text("\(s.now_label.string) · compared with \(s.then_label.string)").font(.caption).foregroundStyle(.secondary)
                }
                Spacer()
                NavigationLink { SpendingView() } label: { Text("Go deeper").font(.subheadline) }
            }
            md(s.headline.string).font(.body)
            if !bar.isEmpty {
                GeometryReader { g in
                    HStack(spacing: 2) {
                        ForEach(Array(bar.enumerated()), id: \.offset) { _, c in
                            Rectangle().fill(Color(hex: c.color.string))
                                .frame(width: max(2, (g.size.width - CGFloat(bar.count - 1) * 2) * CGFloat(c.now.int) / CGFloat(total)))
                                .accessibilityLabel("\(c.name.string), \(Fmt.money(c.now.int))")
                        }
                    }
                }
                .frame(height: 18)
                .clipShape(RoundedRectangle(cornerRadius: 5))
            }
            Grid(alignment: .leading, horizontalSpacing: 10, verticalSpacing: 8) {
                GridRow {
                    Text("Category").gridColumnAlignment(.leading)
                    Text(s.now_range.string).gridColumnAlignment(.trailing)
                    Text("Change").gridColumnAlignment(.trailing)
                }
                .font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                ForEach(Array((all ? cats : Array(cats.prefix(6))).enumerated()), id: \.offset) { _, c in
                    GridRow {
                        HStack(spacing: 6) { Circle().fill(Color(hex: c.color.string)).frame(width: 8, height: 8); Text(c.name.string) }
                        VStack(alignment: .trailing, spacing: 1) {
                            Text(Fmt.money(c.now.int)).monospacedDigit()
                            if c.pending.int > 0 { Text("+\(Fmt.money(c.pending.int)) pending").font(.caption2).foregroundStyle(.secondary) }
                        }
                        ChangeText(v: c.diff.int)
                    }
                    .font(.subheadline)
                }
                Divider().gridCellUnsizedAxes(.horizontal)
                GridRow {
                    Text("Total").bold()
                    Text(Fmt.money(s.now.int)).bold().monospacedDigit()
                    ChangeText(v: s.diff.int).bold()
                }
                .font(.subheadline)
            }
            if cats.count > 6 { Button(all ? "Show less" : "Show all \(cats.count) categories") { all.toggle() }.font(.subheadline) }
            if !s.why.string.isEmpty {
                Divider()
                Text("What drove it").font(.subheadline.weight(.semibold))
                md(s.why.string).font(.subheadline)
                ForEach(s.drivers.array) { x in
                    HStack {
                        VStack(alignment: .leading) {
                            Text(x.vendor.string).font(.subheadline.weight(.semibold))
                            Text("\(x.category_name.string) · \(x.when.string)").font(.caption).foregroundStyle(.secondary)
                        }
                        Spacer()
                        Text(Fmt.money(x.amount.int)).monospacedDigit()
                    }
                }
            }
            if s.pending.total.int > 0 {
                Divider()
                Label("Still pending", systemImage: "clock").font(.subheadline.weight(.semibold))
                md(s.pending.text.string).font(.subheadline)
                DisclosureGroup("See the \(s.pending.count.int) pending charges", isExpanded: $showPending) {
                    ForEach(s.pending.items.array) { x in
                        HStack { Text(x.vendor.string); Text(x.when.string).foregroundStyle(.secondary); Spacer(); Text(Fmt.money(x.amount.int)).monospacedDigit() }.font(.caption)
                    }
                }
                .font(.subheadline)
            }
        }
    }
}

struct NetWorthBrief: View {
    let n: J
    var body: some View {
        Card {
            HStack(alignment: .firstTextBaseline) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("NET WORTH").font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                    Text("How it moved over the last 7 days").font(.caption).foregroundStyle(.secondary)
                }
                Spacer()
                NavigationLink { AccountsView() } label: { Text("Go deeper").font(.subheadline) }
            }
            md(n.headline.string).font(.body)
            if !n.why.string.isEmpty { md(n.why.string).font(.subheadline).foregroundStyle(.secondary) }
            ForEach(["cash", "cards", "investments", "loans", "property"], id: \.self) { g in
                let accts = n.accounts.array.filter { $0.group.string == g }
                if !accts.isEmpty {
                    VStack(spacing: 6) {
                        ForEach(accts) { a in
                            HStack {
                                VStack(alignment: .leading, spacing: 3) {
                                    Text(a.name.string).font(.subheadline)
                                    if !a.utilization.isNil {
                                        ProgressView(value: min(100, a.utilization.double), total: 100).tint(a.utilization.double >= 30 ? Color.orange : Color.series1).frame(width: 110)
                                        Text(String(format: "%.1f%% of %@ used", a.utilization.double, Fmt.money(a.limit.int, compact: true))).font(.caption2).foregroundStyle(.secondary)
                                    }
                                }
                                Spacer()
                                VStack(alignment: .trailing, spacing: 2) {
                                    Text(Fmt.money(a.value.int)).font(.subheadline).monospacedDigit()
                                    ChangeText(v: a.change.int).font(.caption).foregroundStyle(.secondary)
                                }
                            }
                        }
                        if accts.count > 1 {
                            HStack {
                                Text(["cash": "Total cash", "cards": "Total on cards", "investments": "Total invested", "loans": "Total loans", "property": "Total property"][g] ?? "").bold()
                                Spacer()
                                Text(Fmt.money(n.groups[g].value.int)).bold().monospacedDigit()
                            }
                            .font(.subheadline)
                        }
                        Divider()
                    }
                }
            }
        }
    }
}

struct ActionsBrief: View {
    @EnvironmentObject var store: Store
    let actions: [J]
    @State private var all = false

    var body: some View {
        Card {
            HStack(alignment: .firstTextBaseline) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("WHAT TO DO").font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                    Text("Most urgent first").font(.caption).foregroundStyle(.secondary)
                }
                Spacer()
                NavigationLink { InsightsView() } label: { Text("More advice").font(.subheadline) }
            }
            if actions.isEmpty { Label("Nothing needs you right now", systemImage: "checkmark.circle").foregroundStyle(.green) }
            ForEach(all ? actions : Array(actions.prefix(4))) { a in
                VStack(alignment: .leading, spacing: 6) {
                    HStack(alignment: .firstTextBaseline) {
                        Text(a.title.string).font(.subheadline.weight(.semibold))
                        Spacer()
                        if !a.days.isNil {
                            Text(a.days.int == 0 ? "today" : a.days.int == 1 ? "tomorrow" : "in \(a.days.int) days")
                                .font(.caption2).padding(.horizontal, 6).padding(.vertical, 2)
                                .background(Capsule().fill(Color.secondary.opacity(0.12)))
                                .foregroundStyle(a.days.int <= 7 ? Color.orange : Color.secondary)
                        }
                    }
                    md(a.detail.string).font(.caption).foregroundStyle(.secondary)
                    ForEach(Array(a.items.array.enumerated()), id: \.offset) { _, x in
                        HStack { Text(x.name.string); Spacer(); Text(x.when.string).foregroundStyle(.secondary); Text(Fmt.money(x.amount.int)).monospacedDigit() }.font(.caption2)
                    }
                    HStack {
                        if a.kind.string == "limit" && a.amount.int > 0 {
                            Button("Cap at \(Fmt.money(a.amount.int, compact: true))") {
                                _ = store.call("put", ["kind": "budget", "value": ["category": a.category.string, "amount": a.amount.int, "rollover": false]])
                            }
                            .buttonStyle(.bordered).controlSize(.small)
                        }
                        Button("Dismiss") { _ = store.call("dismiss_tip", ["id": a.id]) }.controlSize(.small)
                    }
                }
                .padding(.vertical, 4)
                Divider()
            }
            if actions.count > 4 { Button(all ? "Show less" : "Show \(actions.count - 4) more") { all.toggle() }.font(.subheadline) }
        }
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

