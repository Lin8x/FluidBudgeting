import SwiftUI

/// The account type list from the core, with labels and groups.
@MainActor
enum AcctTypes {
    static func catalog(_ store: Store) -> J { store.call("account_types") }
    static func label(_ store: Store, _ id: String) -> String {
        catalog(store).types.array.first { $0.id == id }?.label.string ?? (id.isEmpty ? "Needs a type" : id)
    }
    static let groupNames = ["cash": "Cash", "investments": "Investments", "retirement": "Retirement and health", "property": "Property", "debt": "Debts"]
    static let taxNames = ["cash": "Cash (interest taxed yearly)", "taxable": "Taxable investments", "pre_tax": "Pre-tax (taxed when you take it out)", "tax_free": "Tax-free (Roth, HSA, 529)", "property": "Property"]
    static let accessNames = ["now": "Spendable today", "days": "In a few days", "retirement": "Mostly after 59½", "hard": "Hard to sell"]
    static let sectionNames = ["cash": "Cash", "investing": "Investing", "workplace": "Workplace retirement", "ira": "IRAs", "health_education": "Health and education", "property": "Property", "debts": "Debts"]
    static let purposeNames = ["spending": "Everyday spending", "emergency": "Emergency fund", "goal": "A goal", "general": "General savings"]
    static let cash = ["checking", "savings", "hysa", "money_market", "cd", "cash"]
}

struct AccountsView: View {
    @EnvironmentObject var store: Store
    @State private var editing: J?
    @State private var adding = false
    @State private var lens = "type"

    var body: some View {
        Query(cmd: "net_worth") { nw in
            let all = store.call("list", ["kind": "account"])
            let byId = Dictionary(uniqueKeysWithValues: all.array.map { ($0.id, $0) })
            let pre = nw.pre_tax.int
            let rate = nw.tax_rate.double
            List {
                SwiftUI.Section {
                    LabeledContent("Net worth") { Money(minor: nw.net.int).bold() }
                    if pre > 0 {
                        LabeledContent("After tax (estimate)") { Money(minor: nw.after_tax.int) }
                    }
                    LabeledContent("Debts") { Money(minor: nw.liabilities.int) }
                } footer: {
                    if pre > 0 { Text("After tax counts pre-tax accounts like a 401(k) at \(Int(100 - rate))%, since income tax is owed when you take the money out.") }
                }
                SwiftUI.Section {
                    Picker("Split by", selection: $lens) {
                        Text("Type").tag("type")
                        Text("Tax").tag("tax")
                        Text("Access").tag("access")
                    }
                    .pickerStyle(.segmented)
                    let slices = (lens == "tax" ? nw.by_tax : lens == "access" ? nw.by_access : nw.by_type).array
                    let names = lens == "tax" ? AcctTypes.taxNames : lens == "access" ? AcctTypes.accessNames : AcctTypes.groupNames
                    let own = max(1, nw.assets.int)
                    ForEach(Array(slices.enumerated()), id: \.offset) { _, sl in
                        LabeledContent {
                            Money(minor: sl.value.int)
                        } label: {
                            Text(names[sl.key.string] ?? sl.key.string)
                            Text("\(Int((Double(sl.value.int) / Double(own) * 100).rounded()))% of what you own").font(.caption).foregroundStyle(.secondary)
                        }
                    }
                } header: { Text("What you own") }
                if nw.needs_type.int > 0 {
                    SwiftUI.Section {
                        Label("\(nw.needs_type.int) accounts need a type. Tap one to confirm what it is.", systemImage: "exclamationmark.triangle").foregroundStyle(.orange)
                    }
                }
                NavigationLink { AccountMixView() } label: { Label("Advice from your account mix", systemImage: "sparkles") }
                ForEach(["cash", "investments", "retirement", "property", "debt"], id: \.self) { g in
                    let list = nw.accounts.array.filter { $0.group.string == g }
                    if !list.isEmpty {
                        SwiftUI.Section(AcctTypes.groupNames[g] ?? g) {
                            ForEach(list) { a in
                                Button { editing = byId[a.id] } label: {
                                    HStack {
                                        VStack(alignment: .leading) {
                                            Text(a.name.string)
                                            Text(subtitle(a)).font(.caption).foregroundStyle(a.needs_type.bool ? .orange : .secondary)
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

    private func subtitle(_ a: J) -> String {
        var bits: [String] = []
        let label = AcctTypes.label(store, a.subtype.string)
        bits.append(a.needs_type.bool ? "Looks like \(label) · needs a type" : label)
        if a.purpose.string == "emergency" { bits.append("Emergency fund") }
        if a.estimated.bool { bits.append("estimated") }
        return bits.joined(separator: " · ")
    }
}

/// Suggestions from the mix of account types: emergency fund, idle cash, card debt, contribution room.
struct AccountMixView: View {
    var body: some View {
        Query(cmd: "account_mix") { m in
            List {
                SwiftUI.Section {
                    LabeledContent("From your account mix") { Text("+" + Fmt.money(m.yearly.int) + " a year").bold() }
                } footer: { Text("Interest saved and earned if you made the money moves below, before tax savings.") }
                if !m.limits.array.isEmpty {
                    SwiftUI.Section("Contributions for \(m.year.int)") {
                        ForEach(Array(m.limits.array.enumerated()), id: \.offset) { _, l in
                            VStack(alignment: .leading, spacing: 4) {
                                HStack {
                                    Text(["work": "401(k) and similar", "ira": "IRAs", "simple": "SIMPLE IRA", "hsa": "HSA"][l.family.string] ?? l.family.string)
                                    Spacer()
                                    Text(Fmt.money(l.contributed.int) + " of " + Fmt.money(l.limit.int)).font(.callout).monospacedDigit()
                                }
                                ProgressView(value: min(1, Double(l.contributed.int) / Double(max(1, l.limit.int))))
                                Text(l.contributed.int >= l.limit.int ? "Maxed" : "\(Fmt.money(l.limit.int - l.contributed.int)) left · until \(l.due.string)").font(.caption).foregroundStyle(.secondary)
                            }
                        }
                    }
                }
                SwiftUI.Section("Suggestions") {
                    if m.recs.array.isEmpty { Text("Nothing to change right now.").foregroundStyle(.secondary) }
                    ForEach(m.recs.array) { r in
                        VStack(alignment: .leading, spacing: 4) {
                            HStack(alignment: .firstTextBaseline) {
                                Text(r.title.string).font(.headline)
                                Spacer()
                                if r.gain.int > 0 {
                                    Text("+" + Fmt.money(r.gain.int)).foregroundStyle(.green).bold().monospacedDigit()
                                }
                            }
                            Text(r.body.string).font(.callout).foregroundStyle(.secondary)
                            if !r.due.string.isEmpty { Text("By \(r.due.string)").font(.caption).foregroundStyle(.secondary) }
                        }
                    }
                }
                if !m.good.array.isEmpty {
                    SwiftUI.Section("Doing well") {
                        ForEach(Array(m.good.array.enumerated()), id: \.offset) { _, g in
                            Label { VStack(alignment: .leading) { Text(g.title.string); Text(g.body.string).font(.caption).foregroundStyle(.secondary) } } icon: { Image(systemName: "checkmark.circle").foregroundStyle(.green) }
                        }
                    }
                }
            }
        }
        .navigationTitle("Advice")
    }
}

struct AccountEditor: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    let account: J?
    @State private var name = ""
    @State private var balance: Double = 0
    @State private var growth: Double = 0
    @State private var contribution: Double = 0
    @State private var hidden = false
    @State private var link = ""
    @State private var creditLimit: Double = 0
    @State private var apr: Double = 0
    @State private var minPayment: Double = 0
    @State private var dueDay: Int = 0
    @State private var subtype = ""
    @State private var purpose = ""
    @State private var apy: Double = 0
    @State private var contributed: Double = 0
    @State private var contributionPct: Double = 0
    @State private var matchPct: Double = 0
    @State private var invested = false

    private var types: [J] { AcctTypes.catalog(store).types.array }
    private var type: J? { types.first { $0.id == subtype } }
    private var kind: String { type?.kind.string ?? account?.kind.string ?? "checking" }
    private var year: Int { Calendar.current.component(.year, from: Date()) }

    private var synced: Bool { ["simplefin", "snaptrade"].contains(account?.source.string ?? "") }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Name", text: $name)
                Picker("Type", selection: $subtype) {
                    if subtype.isEmpty { Text("Pick a type").tag("") }
                    ForEach(AcctTypes.catalog(store).sections.array.map(\.string), id: \.self) { sec in
                        SwiftUI.Section(AcctTypes.sectionNames[sec] ?? sec) {
                            ForEach(types.filter { $0.section.string == sec }) { t in Text(t.label.string).tag(t.id) }
                        }
                    }
                }
                .pickerStyle(.navigationLink)
                .onChange(of: subtype) { _, new in
                    if AcctTypes.cash.contains(new) { if purpose.isEmpty { purpose = (new == "checking" || new == "cash") ? "spending" : "general" } } else { purpose = "" }
                }
                if synced {
                    LabeledContent("Balance") { Money(minor: account?.balance.int ?? 0) }
                    Text("Updated automatically from your bank.").font(.caption).foregroundStyle(.secondary)
                } else {
                    TextField("Balance", value: $balance, format: .currency(code: Fmt.currency)).keyboardType(.numbersAndPunctuation)
                }
                if AcctTypes.cash.contains(subtype) {
                    SwiftUI.Section("Cash") {
                        Picker("What it's for", selection: $purpose) {
                            ForEach(["spending", "emergency", "goal", "general"], id: \.self) { Text(AcctTypes.purposeNames[$0] ?? $0).tag($0) }
                        }
                        TextField("Interest rate (APY %)", value: $apy, format: .number).keyboardType(.decimalPad)
                    }
                }
                if !(type?.limit.string ?? "").isEmpty {
                    SwiftUI.Section {
                        TextField("Put in for \(String(year)) so far", value: $contributed, format: .currency(code: Fmt.currency)).keyboardType(.decimalPad)
                        if type?.limit.string == "work" {
                            TextField("You put in (% of pay)", value: $contributionPct, format: .number).keyboardType(.decimalPad)
                            TextField("Employer matches up to (%)", value: $matchPct, format: .number).keyboardType(.decimalPad)
                        }
                        if subtype == "hsa" { Toggle("Invested", isOn: $invested) }
                    } header: { Text("Contributions") } footer: { Text("Leave at zero to count deposits from synced transactions.") }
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
                    Button("Save") { save(); dismiss() }.disabled(name.isEmpty || subtype.isEmpty)
                }
            }
            .onAppear(perform: load)
        }
    }

    private func load() {
        guard let a = account else { return }
        name = a.name.string
        subtype = a.subtype.string
        if subtype.isEmpty {
            subtype = store.call("account_guesses").array.first { $0.id == a.id }?.subtype.string ?? ""
        }
        purpose = a.purpose.string
        apy = a.apy.double
        contributed = a.contributed_year.int == Int64(year) ? Double(a.contributed.int) / 100 : 0
        contributionPct = a.contribution_pct.double
        matchPct = a.match_pct.double
        invested = a.invested.bool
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
        v["subtype"] = subtype
        v["purpose"] = AcctTypes.cash.contains(subtype) ? purpose : ""
        v["apy"] = apy
        let put = Int64((contributed * 100).rounded())
        v["contributed"] = put
        v["contributed_year"] = put > 0 ? year : 0
        v["contribution_pct"] = contributionPct
        v["match_pct"] = matchPct
        v["invested"] = invested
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
