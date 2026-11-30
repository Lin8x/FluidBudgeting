import SwiftUI

/// First run: make everything automatic. Bank sync and price updates come first.
struct OnboardingView: View {
    @EnvironmentObject var store: Store
    @State private var token = ""
    @State private var busy = false
    @State private var error: String?
    @State private var connected = false
    @State private var autoPrices = true
    @State private var currency = "USD"

    var body: some View {
        NavigationStack {
            Form {
                SwiftUI.Section {
                    Label("Connect your banks once and transactions, balances and investments update on their own.", systemImage: "arrow.triangle.2.circlepath")
                    Link("Get a SimpleFIN setup token", destination: URL(string: "https://beta-bridge.simplefin.org/")!)
                    TextField("Paste setup token", text: $token, axis: .vertical).font(.callout.monospaced()).lineLimit(3)
                    Button(connected ? "Connected" : "Connect banks") { Task { await connect() } }
                        .disabled(token.isEmpty || busy || connected)
                    if let error { Text(error).foregroundStyle(.red).font(.footnote) }
                } header: {
                    Text("Automatic bank sync")
                } footer: {
                    Text("SimpleFIN Bridge is a paid read-only service (about $15 a year) that talks to your banks. It can't move money. Your access key is stored only inside your encrypted vault. You can also import CSV, OFX, QFX or QIF files instead.")
                }
                SwiftUI.Section {
                    Toggle("Update investment prices automatically", isOn: $autoPrices)
                } footer: {
                    Text("Prices come from Stooq (stocks and funds) and CoinGecko (crypto). Only ticker symbols are sent, never amounts or account names.")
                }
                SwiftUI.Section("Currency") {
                    Picker("Main currency", selection: $currency) {
                        ForEach(["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "INR", "MXN", "BRL"], id: \.self) { Text($0) }
                    }
                }
                SwiftUI.Section {
                    Button("Done") { finish() }.bold()
                }
            }
            .navigationTitle("Make it automatic")
        }
    }

    private func connect() async {
        busy = true
        defer { busy = false }
        do {
            try await Automation.connectSimplefin(store, setupToken: token)
            connected = true
            error = nil
            token = ""
        } catch {
            self.error = describe(error)
        }
    }

    private func finish() {
        store.setSetting("auto_prices", autoPrices)
        store.setSetting("currency", currency)
        store.onboarding = false
        Task { await store.runAuto(force: true) }
    }
}
