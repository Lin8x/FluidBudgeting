import SwiftUI

struct AccountsView: View {
    @EnvironmentObject var store: Store
    @State private var editing: J?
    @State private var adding = false

    var body: some View {
        Query(cmd: "net_worth") { nw in
            let all = store.call("list", ["kind": "account"])
            let byId = Dictionary(uniqueKeysWithValues: all.array.map { ($0.id, $0) })
            List {
                SwiftUI.Section {
                    LabeledContent("Net worth") { Money(minor: nw.net.int).bold() }
                    LabeledContent("Cash") { Money(minor: nw.cash.int) }
                    LabeledContent("Investments") { Money(minor: nw.investments.int) }
                    LabeledContent("Property and vehicles") { Money(minor: nw.property.int) }
                    LabeledContent("Debts") { Money(minor: nw.liabilities.int) }
                }
                SwiftUI.Section("Accounts") {
                    ForEach(nw.accounts.array) { a in
                        Button { editing = byId[a.id] } label: {
                            HStack {
                                VStack(alignment: .leading) {
                                    Text(a.name.string)
                                    Text(a.kind.string.capitalized + (a.estimated.bool ? " · estimated" : "")).font(.caption).foregroundStyle(.secondary)
                                }
                                Spacer()
                                Money(minor: a.value.int)
                            }
                        }
                        .tint(.primary)
                        .swipeActions(edge: .leading) {
                            if let acc = byId[a.id], !acc.link.string.isEmpty {
                                Button("Open app") { LinkedApps.open(store, id: acc.link.string) }.tint(.blue)
                            }
                        }
                    }
                }
                let hidden = all.array.filter { $0.hidden.bool && !$0.archived.bool }
                if !hidden.isEmpty {
                    SwiftUI.Section("Hidden from totals") {
                        ForEach(hidden) { a in Button(a.name.string) { editing = a }.tint(.secondary) }
                    }
                }
            }
        }
        .navigationTitle("Accounts")
        .toolbar { Button { adding = true } label: { Image(systemName: "plus") }.accessibilityLabel(Text("Add account")) }
        .sheet(item: $editing) { AccountEditor(account: $0) }
        .sheet(isPresented: $adding) { AccountEditor(account: nil) }
    }
}

struct AccountEditor: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    let account: J?
    @State private var name = ""
    @State private var kind = "checking"
    @State private var balance: Double = 0
    @State private var growth: Double = 0
    @State private var contribution: Double = 0
    @State private var hidden = false
    @State private var link = ""
    @State private var creditLimit: Double = 0
    @State private var apr: Double = 0
    @State private var minPayment: Double = 0
    @State private var dueDay: Int = 0

    static let kinds = ["checking", "savings", "credit", "investment", "retirement", "crypto", "loan", "mortgage", "property", "vehicle", "cash", "other"]

    private var synced: Bool { ["simplefin", "snaptrade"].contains(account?.source.string ?? "") }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Name", text: $name)
                Picker("Type", selection: $kind) { ForEach(Self.kinds, id: \.self) { Text($0.capitalized) } }
                if synced {
                    LabeledContent("Balance") { Money(minor: account?.balance.int ?? 0) }
                    Text("Updated automatically from your bank.").font(.caption).foregroundStyle(.secondary)
                } else {
                    TextField("Balance", value: $balance, format: .currency(code: Fmt.currency)).keyboardType(.numbersAndPunctuation)
                }
                if ["credit", "loan", "mortgage"].contains(kind) {
                    SwiftUI.Section {
                        if kind == "credit" {
                            TextField("Credit limit", value: $creditLimit, format: .currency(code: Fmt.currency)).keyboardType(.decimalPad)
                        }
                        TextField("APR (%)", value: $apr, format: .number).keyboardType(.decimalPad)
                        TextField("Minimum payment", value: $minPayment, format: .currency(code: Fmt.currency)).keyboardType(.decimalPad)
                        Stepper(dueDay == 0 ? "Payment due day: not set" : "Payment due day: \(dueDay)", value: $dueDay, in: 0...31)
                    } header: { Text("Debt") } footer: { Text("Used for the payoff plan and interest. Leave at zero to use typical rates.") }
                }
                SwiftUI.Section("Forecast") {
                    TextField("Growth per year (%)", value: $growth, format: .number).keyboardType(.numbersAndPunctuation)
                    TextField("Monthly contribution", value: $contribution, format: .currency(code: Fmt.currency)).keyboardType(.decimalPad)
                }
                Picker("Bank app", selection: $link) {
                    Text("None").tag("")
                    ForEach(store.call("list", ["kind": "link"]).array.sorted { $0.name.string < $1.name.string }) { Text($0.name.string).tag($0.id) }
                }
                Toggle("Hide from totals", isOn: $hidden)
                if let account {
                    Button("Delete account", role: .destructive) {
                        store.call("delete", ["kind": "account", "id": account.id])
                        dismiss()
                    }
                }
            }
            .navigationTitle(account == nil ? "New account" : "Account")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save(); dismiss() }.disabled(name.isEmpty)
                }
            }
            .onAppear(perform: load)
        }
    }

    private func load() {
        guard let a = account else { return }
        name = a.name.string
        kind = a.kind.string
        balance = Double(a.balance.int) / 100
        growth = a.growth_rate.double
        contribution = Double(a.contribution.int) / 100
        hidden = a.hidden.bool
        link = a.link.string
        creditLimit = Double(a.credit_limit.int) / 100
        apr = a.apr.double
        minPayment = Double(a.min_payment.int) / 100
        dueDay = Int(a.due_day.int)
    }

    private func save() {
        var v = (account?.raw as? [String: Any]) ?? ["currency": Fmt.currency]
        v["name"] = name
        v["kind"] = kind
        v["growth_rate"] = growth
        v["contribution"] = Int64((contribution * 100).rounded())
        v["hidden"] = hidden
        v["link"] = link
        v["credit_limit"] = Int64((creditLimit * 100).rounded())
        v["apr"] = apr
        v["min_payment"] = Int64((minPayment * 100).rounded())
        v["due_day"] = dueDay
        if !synced {
            let liability = ["credit", "loan", "mortgage"].contains(kind)
            let minor = Int64((balance * 100).rounded())
            v["balance"] = liability ? -abs(minor) : minor
            v["balance_date"] = Fmt.today
        }
        store.call("put", ["kind": "account", "value": v])
    }
}
