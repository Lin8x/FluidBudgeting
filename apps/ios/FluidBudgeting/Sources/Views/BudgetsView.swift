import SwiftUI

struct BudgetsView: View {
    @EnvironmentObject var store: Store
    @State private var adding = false

    var body: some View {
        Query(cmd: "budgets") { bs in
            List {
                if bs.array.isEmpty {
                    ContentUnavailableView("No budgets", systemImage: "gauge.with.dots.needle.33percent", description: Text("Set a monthly limit for any category."))
                }
                ForEach(bs.array) { b in
                    BudgetBar(b: b)
                        .swipeActions { Button("Delete", role: .destructive) { store.call("delete", ["kind": "budget", "id": b.id]) } }
                }
            }
        }
        .navigationTitle("Budgets")
        .toolbar { Button { adding = true } label: { Image(systemName: "plus") }.accessibilityLabel(Text("Add budget")) }
        .sheet(isPresented: $adding) { BudgetEditor() }
    }
}

struct BudgetEditor: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    @State private var category = ""
    @State private var amount: Double = 300
    @State private var rollover = false

    var body: some View {
        NavigationStack {
            Form {
                Picker("Category", selection: $category) {
                    ForEach(store.call("list", ["kind": "category"]).array.filter { !$0.income.bool && !$0.excluded.bool }.sorted { $0.name.string < $1.name.string }) {
                        Text($0.name.string).tag($0.id)
                    }
                }
                TextField("Monthly limit", value: $amount, format: .currency(code: Fmt.currency)).keyboardType(.decimalPad)
                Toggle("Carry unspent money to next month", isOn: $rollover)
            }
            .navigationTitle("New budget")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Add") {
                        store.call("put", ["kind": "budget", "value": ["category": category, "amount": Int64(amount * 100), "rollover": rollover, "start": String(Fmt.today.prefix(7))]])
                        dismiss()
                    }
                    .disabled(category.isEmpty || amount <= 0)
                }
            }
        }
    }
}
