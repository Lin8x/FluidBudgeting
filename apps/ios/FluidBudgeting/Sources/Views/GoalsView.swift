import SwiftUI

/// Goals plus month and year comparisons.
struct GoalsView: View {
    @EnvironmentObject var store: Store
    @State private var period = "month"
    @State private var adding = false

    var body: some View {
        List {
            Query(cmd: "goals") { goals in
                SwiftUI.Section("Goals") {
                    if goals.array.isEmpty { Text("No goals yet. Try a 6-month emergency fund or a dining limit.").foregroundStyle(.secondary) }
                    ForEach(goals.array.filter { !$0.archived.bool }) { g in
                        GoalRow(g: g)
                            .swipeActions {
                                Button("Delete", role: .destructive) { store.call("delete", ["kind": "goal", "id": g.id]) }
                                Button("Archive") { store.call("put", ["kind": "goal", "value": ["id": g.id, "archived": true] as [String: Any]]) }
                            }
                    }
                }
            }
            SwiftUI.Section {
                Picker("Period", selection: $period) {
                    Text("This month").tag("month")
                    Text("Last month").tag("last_month")
                    Text("vs last year").tag("month_yoy")
                    Text("Year to date").tag("ytd")
                }
                .pickerStyle(.segmented)
                Query(cmd: "compare", args: ["period": period]) { c in
                    VStack(alignment: .leading, spacing: 6) {
                        Text(c.label.string).font(.caption).foregroundStyle(.secondary)
                        if !c.complete.bool { Text("Your data doesn't go back far enough for percent changes yet.").font(.caption).foregroundStyle(.orange) }
                        DeltaRow(label: "Spent \(Fmt.money(c.spent.now.int, compact: true))", change: c.spent, goodWhenDown: true)
                        DeltaRow(label: "Income \(Fmt.money(c.income.now.int, compact: true))", change: c.income)
                        DeltaRow(label: "Left over \(Fmt.money(c.net.now.int, compact: true))", change: c.net)
                        Divider()
                        ForEach(Array(c.categories.array.enumerated()), id: \.offset) { _, row in
                            HStack {
                                Dot(hex: row.color.string)
                                DeltaRow(label: "\(row.name.string)  \(Fmt.money(row.change.now.int))", change: row.change, goodWhenDown: true)
                            }
                        }
                    }
                }
            } header: { Text("Compare spending") }
        }
        .navigationTitle("Goals")
        .toolbar { Button { adding = true } label: { Image(systemName: "plus") }.accessibilityLabel(Text("Add goal")) }
        .sheet(isPresented: $adding) { NavigationStack { GoalForm() } }
    }
}

struct GoalForm: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    @State private var kind = "save"
    @State private var name = ""
    @State private var target = ""
    @State private var category = ""
    @State private var hasDue = false
    @State private var due = Date().addingTimeInterval(86400 * 365)

    var body: some View {
        Form {
            Picker("Type", selection: $kind) {
                Text("Save up").tag("save")
                Text("Spend less").tag("spend_less")
                Text("Pay off debt").tag("pay_off")
                Text("Reach a net worth").tag("net_worth")
                Text("Grow investments").tag("invest")
            }
            TextField("Name", text: $name)
            if kind == "spend_less" {
                Picker("Category", selection: $category) {
                    Text("All spending").tag("")
                    ForEach(store.call("list", ["kind": "category"]).array) { c in Text(c.name.string).tag(c.id) }
                }
                TextField("Monthly limit", text: $target).keyboardType(.decimalPad)
            } else if kind != "pay_off" {
                TextField("Target amount", text: $target).keyboardType(.decimalPad)
            }
            if kind != "spend_less" {
                Toggle("Target date", isOn: $hasDue)
                if hasDue { DatePicker("By", selection: $due, displayedComponents: .date) }
            }
        }
        .navigationTitle("Add goal")
        .toolbar {
            ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            ToolbarItem(placement: .confirmationAction) {
                Button("Save") {
                    let f = DateFormatter()
                    f.dateFormat = "yyyy-MM-dd"
                    f.locale = Locale(identifier: "en_US_POSIX")
                    var v: [String: Any] = [
                        "kind": kind, "name": name.isEmpty ? defaultName : name, "category": category,
                        "target": Int64((Double(target.filter { "0123456789.".contains($0) }) ?? 0) * 100),
                        "due": hasDue && kind != "spend_less" ? f.string(from: due) : "", "created": Fmt.today,
                    ]
                    if kind == "pay_off" { v["start"] = store.call("debts").total.int }
                    store.call("put", ["kind": "goal", "value": v])
                    dismiss()
                }
            }
        }
    }

    private var defaultName: String {
        switch kind {
        case "spend_less": "Spend less"
        case "pay_off": "Pay off debt"
        case "net_worth": "Reach a net worth"
        case "invest": "Grow investments"
        default: "Save up"
        }
    }
}
