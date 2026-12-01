import SwiftUI

/// What changes if you move to another U.S. city or state: take-home pay after state tax,
/// housing, everyday prices and sales tax, applied to your own spending.
struct MovingView: View {
    @EnvironmentObject var store: Store
    @State private var from = ""
    @State private var to = "m:austin"
    @State private var pay = "same"
    @State private var salary = ""

    var args: [String: Any] {
        var a: [String: Any] = ["from": from, "to": to, "pay": pay]
        if let s = Double(salary.filter { "0123456789.".contains($0) }), s > 0 { a["salary"] = Int64(s * 100) }
        return a
    }

    var body: some View {
        Query(cmd: "places") { places in
            List {
                SwiftUI.Section {
                    PlacePicker(title: "Where you live now", places: places, selection: $from)
                    PlacePicker(title: "Where you might move", places: places, selection: $to)
                    Picker("Your pay", selection: $pay) {
                        Text("Keep my pay").tag("same")
                        Text("Follows local wages").tag("local")
                    }
                    .pickerStyle(.segmented)
                    TextField("Yearly pay before tax (optional)", text: $salary).keyboardType(.decimalPad)
                }
                Query(cmd: "moving", args: args) { r in
                    MovingResult(r: r)
                        .onAppear { if from.isEmpty { from = r.from.id } }
                }
            }
        }
        .navigationTitle("Moving")
    }
}

/// A state, then a city in it.
private struct PlacePicker: View {
    let title: String
    let places: J
    @Binding var selection: String

    private var cities: [J] { places.cities.array }
    private var state: String { cities.first { $0.id == selection }?.state.string ?? "" }

    var body: some View {
        Picker("\(title): state", selection: Binding(get: { state }, set: { st in
            if let first = cities.first(where: { $0.state.string == st && $0.main.bool }) ?? cities.first(where: { $0.state.string == st }) { selection = first.id }
        })) {
            if state.isEmpty { Text("Choose…").tag("") }
            ForEach(Array(places.states.array.enumerated()), id: \.offset) { _, s in Text(s.name.string).tag(s.code.string) }
        }
        Picker("\(title): city", selection: $selection) {
            ForEach(cities.filter { $0.state.string == state }) { c in Text(c.name.string).tag(c.id) }
        }
        .disabled(state.isEmpty)
    }
}

private struct MovingResult: View {
    let r: J

    var body: some View {
        Group {
            SwiftUI.Section {
                md(r.headline.string).font(.body)
                Row(label: "Take-home pay", now: r.take_home.now.int, there: r.take_home.there.int, goodWhenUp: true)
                Row(label: "Monthly costs", now: r.costs.now.int, there: r.costs.there.int, goodWhenUp: false)
                Row(label: "Left over each month", now: r.left.now.int, there: r.left.there.int, goodWhenUp: true).bold()
            } footer: {
                Text(r.basis.string == "yours" ? "Based on your spending over the last three months, adjusted for prices there." : "Based on typical costs for your household.")
            }
            SwiftUI.Section("Month by month") {
                ForEach(Array(r.rows.array.enumerated()), id: \.offset) { _, x in
                    Row(label: x.name.string, now: x.now.int, there: x.there.int, goodWhenUp: false)
                }
            }
            if !r.why.array.isEmpty {
                SwiftUI.Section("What changes") {
                    ForEach(Array(r.why.array.enumerated()), id: \.offset) { _, w in md(w.string).font(.subheadline) }
                }
            }
            facts
        }
    }

    private var facts: some View {
        SwiftUI.Section {
            Fact(label: "Price level (U.S. = 100)", now: String(format: "%.1f", r.from.price.double), there: String(format: "%.1f", r.to.price.double))
            Fact(label: "Two-bedroom rent", now: Fmt.money(r.from.rent.int, compact: false), there: Fmt.money(r.to.rent.int, compact: false))
            Fact(label: "State and local income tax", now: pct(r.from.income_tax.double), there: pct(r.to.income_tax.double))
            Fact(label: "Sales tax", now: "\(r.from.sales_tax.double)%", there: "\(r.to.sales_tax.double)%")
            Fact(label: "Property tax", now: "\(r.from.property_tax.double)%", there: "\(r.to.property_tax.double)%")
        } header: {
            Text("\(r.from.name.string) → \(r.to.name.string)")
        } footer: {
            Text(r.sources.string)
        }
    }

    func pct(_ x: Double) -> String { x == 0 ? "None" : "\(x)%" }

    private struct Row: View {
        let label: String
        let now: Int64
        let there: Int64
        let goodWhenUp: Bool

        var body: some View {
            let d = there - now
            HStack {
                Text(label)
                Spacer()
                VStack(alignment: .trailing, spacing: 1) {
                    Text(Fmt.money(there, compact: false)).monospacedDigit()
                    Text(d == 0 ? "—" : (d > 0 ? "+" : "−") + Fmt.money(abs(d), compact: false))
                        .font(.caption).monospacedDigit()
                        .foregroundStyle(d == 0 ? Color.secondary : ((d > 0) == goodWhenUp ? Color.good : Color.bad))
                }
            }
        }
    }

    private struct Fact: View {
        let label: String
        let now: String
        let there: String

        var body: some View {
            HStack {
                Text(label).font(.subheadline)
                Spacer()
                Text(now).foregroundStyle(.secondary).monospacedDigit()
                Image(systemName: "arrow.right").font(.caption2).foregroundStyle(.tertiary)
                Text(there).monospacedDigit()
            }
        }
    }
}
