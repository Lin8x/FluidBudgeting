import Charts
import SwiftUI

struct ForecastView: View {
    @EnvironmentObject var store: Store
    @State private var years = 30

    var body: some View {
        Query(cmd: "forecast", args: ["years": years]) { f in
            List {
                SwiftUI.Section {
                    Picker("Years", selection: $years) { ForEach([5, 10, 20, 30, 40], id: \.self) { Text("\($0) years") } }
                        .pickerStyle(.segmented)
                    let pts = f.points.array
                    if !store.hideAmounts && !pts.isEmpty {
                        // One measure, one axis: expected line with the conservative-to-optimistic band.
                        Chart(pts, id: \.year.int) { p in
                            AreaMark(x: .value("Year", p.year.int), yStart: .value("Conservative", Double(p.low.int) / 100), yEnd: .value("Optimistic", Double(p.high.int) / 100))
                                .foregroundStyle(Color.series1.opacity(0.15))
                            LineMark(x: .value("Year", p.year.int), y: .value("Expected", Double(p.expected.int) / 100))
                                .foregroundStyle(Color.series1)
                                .lineStyle(StrokeStyle(lineWidth: 2))
                        }
                        .chartXScale(domain: .automatic(includesZero: false))
                        .chartYAxis { AxisMarks(position: .trailing) { _ in AxisGridLine().foregroundStyle(.quaternary); AxisValueLabel() } }
                        .frame(height: 240)
                    }
                    if let last = pts.last {
                        LabeledContent("Expected in \(last.year.int)") { Money(minor: last.expected.int, compact: true).bold() }
                        LabeledContent("Conservative") { Money(minor: last.low.int, compact: true) }
                        LabeledContent("Optimistic") { Money(minor: last.high.int, compact: true) }
                    }
                } footer: {
                    Text("Uses each account's growth rate and monthly contribution (\(Fmt.money(f.monthly_savings.int)) a month in total). The band is 3 points lower and higher per year. Change rates in Accounts.")
                }
            }
        }
        .navigationTitle("Forecast")
    }
}
