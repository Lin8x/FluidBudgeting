import Charts
import SwiftUI

struct InvestmentsView: View {
    @EnvironmentObject var store: Store
    @State private var editing: J?
    @State private var adding = false
    @State private var busy = false

    private func value(_ h: J) -> Int64 { Int64((h.quantity.double * h.price.double * 100).rounded()) }

    var body: some View {
        Query(cmd: "list", args: ["kind": "holding"]) { hs in
            let holdings = hs.array.sorted { value($0) > value($1) }
            let total = holdings.reduce(Int64(0)) { $0 + value($1) }
            let cost = holdings.reduce(Int64(0)) { $0 + $1.cost_basis.int }
            List {
                SwiftUI.Section {
                    LabeledContent("Market value") { Money(minor: total).bold() }
                    LabeledContent("Cost basis") { Money(minor: cost) }
                    LabeledContent("Gain") {
                        Text(Fmt.money(total - cost, sign: true) + (cost > 0 ? " (\(Fmt.percent(Double(total - cost) / Double(cost) * 100)))" : ""))
                            .foregroundStyle(total >= cost ? .green : .red).monospacedDigit()
                    }
                } footer: {
                    let at = store.settings.prices_at.double
                    if at > 0 {
                        Text("Prices updated \(Date(timeIntervalSince1970: at / 1000).formatted(.relative(presentation: .named))). They refresh on their own every hour.")
                    }
                }
                SwiftUI.Section("Holdings") {
                    ForEach(holdings) { h in
                        Button { editing = h } label: {
                            HStack {
                                VStack(alignment: .leading) {
                                    Text(h.symbol.string).bold()
                                    Text("\(h.quantity.double.formatted()) × \(h.price.double.formatted(.currency(code: Fmt.currency)))")
                                        .font(.caption).foregroundStyle(.secondary).opacity(store.hideAmounts ? 0 : 1)
                                }
                                Spacer()
                                Money(minor: value(h))
                            }
                        }
                        .tint(.primary)
                    }
                }
            }
            .refreshable { await refresh() }
        }
        .navigationTitle("Investments")
        .toolbar {
            Button { adding = true } label: { Image(systemName: "plus") }.accessibilityLabel(Text("Add holding"))
        }
        .sheet(item: $editing) { HoldingEditor(holding: $0) }
        .sheet(isPresented: $adding) { HoldingEditor(holding: nil) }
    }

    private func refresh() async {
        busy = true
        let n = await Automation.refreshPrices(store)
        store.show(n > 0 ? "Updated \(n) prices" : "Prices are up to date")
        busy = false
    }
}

struct HoldingEditor: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    let holding: J?
    @State private var account = ""
    @State private var symbol = ""
    @State private var quantity: Double = 0
    @State private var cls = "etf"
    @State private var cost: Double = 0

    var body: some View {
        NavigationStack {
            Form {
                Picker("Account", selection: $account) {
                    ForEach(store.call("list", ["kind": "account"]).array.filter { ["investment", "retirement", "crypto"].contains($0.kind.string) }) {
                        Text($0.name.string).tag($0.id)
                    }
                }
                TextField("Symbol (VTI, BTC)", text: $symbol).textInputAutocapitalization(.characters).autocorrectionDisabled()
                TextField("Quantity", value: $quantity, format: .number).keyboardType(.decimalPad)
                Picker("Type", selection: $cls) {
                    ForEach(["stock", "etf", "fund", "crypto", "bond", "cash"], id: \.self) { Text($0.uppercased()) }
                }
                TextField("Total cost", value: $cost, format: .currency(code: Fmt.currency)).keyboardType(.decimalPad)
                if let holding {
                    Button("Delete holding", role: .destructive) {
                        store.call("delete", ["kind": "holding", "id": holding.id])
                        dismiss()
                    }
                }
            }
            .navigationTitle(holding == nil ? "New holding" : symbol)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        var v = (holding?.raw as? [String: Any]) ?? [:]
                        v["account"] = account
                        v["symbol"] = symbol.uppercased().trimmingCharacters(in: .whitespaces)
                        v["quantity"] = quantity
                        v["class"] = cls
                        v["cost_basis"] = Int64((cost * 100).rounded())
                        store.call("put", ["kind": "holding", "value": v])
                        dismiss()
                        Task { await Automation.refreshPrices(store) }
                    }
                    .disabled(account.isEmpty || symbol.isEmpty)
                }
            }
            .onAppear {
                guard let h = holding else { return }
                account = h.account.string
                symbol = h.symbol.string
                quantity = h.quantity.double
                cls = h["class"].string
                cost = Double(h.cost_basis.int) / 100
            }
        }
    }
}
