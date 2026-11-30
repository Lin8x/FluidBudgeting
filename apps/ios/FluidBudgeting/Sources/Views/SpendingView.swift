import Charts
import SwiftUI

struct SpendingView: View {
    @EnvironmentObject var store: Store
    @State private var offset = 0
    @State private var byVendor = false

    var body: some View {
        let bounds = monthBounds(offset)
        let from = bounds.0
        let to = bounds.1
        List {
            SwiftUI.Section {
                HStack {
                    Button { offset -= 1 } label: { Image(systemName: "chevron.left") }
                    Spacer()
                    Text(isoDate(from).formatted(.dateTime.month(.wide).year())).font(.headline)
                    Spacer()
                    Button { offset += 1 } label: { Image(systemName: "chevron.right") }.disabled(offset >= 0)
                }
                .buttonStyle(.borderless)
            }
            Query(cmd: "spending", args: ["from": from, "to": to, "top": 25]) { s in
                SwiftUI.Section {
                    HStack {
                        VStack(alignment: .leading) { Text("Spent").font(.caption).foregroundStyle(.secondary); Money(minor: s.spent.int).font(.title2.bold()) }
                        Spacer()
                        VStack(alignment: .trailing) { Text("Income").font(.caption).foregroundStyle(.secondary); Money(minor: s.income.int).font(.title3) }
                    }
                    Picker("Group by", selection: $byVendor) {
                        Text("Categories").tag(false)
                        Text("Vendors").tag(true)
                    }
                    .pickerStyle(.segmented)
                    let rows = Array((byVendor ? s.by_vendor : s.by_category).array.prefix(12))
                    if !rows.isEmpty && !store.hideAmounts {
                        // Magnitude, one hue: horizontal bars sorted largest first.
                        Chart(rows) { b in
                            BarMark(x: .value("Amount", Double(b.amount.int) / 100), y: .value("Name", b.name.string))
                                .foregroundStyle(Color.series1)
                                .cornerRadius(4)
                        }
                        .chartXAxis { AxisMarks { _ in AxisGridLine().foregroundStyle(.quaternary); AxisValueLabel() } }
                        .frame(height: CGFloat(rows.count) * 28 + 20)
                    }
                    ForEach(rows) { b in
                        NavigationLink {
                            TransactionsView(filter: byVendor ? ["vendor": b.id, "from": from, "to": to] : ["category": b.id, "from": from, "to": to], title: b.name.string)
                        } label: {
                            HStack {
                                Dot(hex: byVendor ? "#257de0" : b.color.string)
                                Text(b.name.string)
                                Spacer()
                                Text("\(b.count.int)").font(.caption).foregroundStyle(.secondary)
                                Money(minor: b.amount.int)
                            }
                        }
                    }
                }
                SwiftUI.Section("Biggest payments") {
                    ForEach(s.biggest.array.prefix(10)) { TxnRow(t: $0) }
                }
            }
        }
        .navigationTitle("Spending")
    }
}
