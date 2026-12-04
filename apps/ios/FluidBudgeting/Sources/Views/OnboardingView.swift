import SwiftUI

/// First run: a welcome, a little about you (city, age, income), connecting banks, picking a
/// budget split, then making it automatic. Face ID or Touch ID is offered when it finishes.
struct OnboardingView: View {
    @EnvironmentObject var store: Store
    @State private var page = 0
    @State private var token = ""
    @State private var busy = false
    @State private var error: String?
    @State private var connected = false
    @State private var autoPrices = true
    @State private var currency = "USD"
    @State private var state = ""
    @State private var city = ""
    @State private var age = ""
    @State private var income = ""
    @State private var split = "50_30_20"

    private var places: J { store.call("places") }
    private var presets: [J] { store.call("transfers").presets.array }

    var body: some View {
        NavigationStack {
            Form {
                switch page {
                case 0: welcome
                case 1: about
                case 2: connect
                case 3: splitPicker
                default: automatic
                }
            }
            .id(page)
            .transition(.asymmetric(insertion: .move(edge: .trailing).combined(with: .opacity), removal: .opacity))
            .navigationTitle(["Welcome", "About you", "Connect your banks", "Split your pay", "Make it automatic"][min(page, 4)])
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    if page > 0 { Button { page -= 1 } label: { Label("Back", systemImage: "chevron.backward") }.labelStyle(.titleAndIcon) }
                }
                ToolbarItem(placement: .principal) { Text("Step \(page + 1) of 5").font(.caption).foregroundStyle(.secondary) }
                ToolbarItem(placement: .topBarTrailing) { Button("Skip intro") { finish() } }
            }
        }
        .animation(reduceMotion ? nil : .easeOut(duration: 0.25), value: page)
        .onAppear(perform: prefill)
    }

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    /// Start from what's already saved, so About you never has to be typed twice.
    private func prefill() {
        let p = store.settings["profile"]
        if state.isEmpty { state = p["state"].string }
        if city.isEmpty, !p["metro"].string.isEmpty { city = "m:" + p["metro"].string }
        if age.isEmpty, p["age"].int > 0 { age = String(p["age"].int) }
        if income.isEmpty, p["income"].int > 0 { income = String(p["income"].int / 100) }
    }

    @ViewBuilder private var welcome: some View {
        SwiftUI.Section {
            Label("Locked and private. Everything is encrypted on your device.", systemImage: "lock")
            Label("Keeps itself up to date once your banks are connected.", systemImage: "arrow.triangle.2.circlepath")
            Label("Tells you what to do next: budgets, goals, a 50/30/20 split and tips.", systemImage: "target")
        } footer: {
            Text("A minute of setup so it works for you from day one.")
        }
        SwiftUI.Section { Button("Let's set it up") { page = 1 }.bold() }
    }

    @ViewBuilder private var about: some View {
        SwiftUI.Section {
            Picker("State", selection: Binding(get: { state }, set: { st in
                state = st
                city = (cities(in: st).first { $0.main.bool } ?? cities(in: st).first)?.id ?? ""
            })) {
                Text("Choose…").tag("")
                ForEach(Array(places.states.array.enumerated()), id: \.offset) { _, s in Text(s.name.string).tag(s.code.string) }
            }
            Picker("City", selection: $city) {
                ForEach(cities(in: state)) { c in Text(c.name.string).tag(c.id) }
                Text("Somewhere else in the state").tag("")
            }
            .disabled(state.isEmpty)
            TextField("Age", text: $age).keyboardType(.numberPad)
            TextField("Yearly income before tax", text: $income).keyboardType(.decimalPad)
        } footer: {
            Text("Used for salary checks, local prices and an investing mix. Stored encrypted on your device.")
        }
        SwiftUI.Section {
            Button("Next") { saveAbout(); page = 2 }.bold()
            Button("Skip for now") { page = 2 }
        }
    }

    private func cities(in st: String) -> [J] { places.cities.array.filter { $0.state.string == st } }

    @ViewBuilder private var connect: some View {
        SwiftUI.Section {
            Link("Get a SimpleFIN setup token", destination: URL(string: "https://beta-bridge.simplefin.org/")!)
            TextField("Paste setup token", text: $token, axis: .vertical).font(.callout.monospaced()).lineLimit(3)
            Button(connected ? "Connected" : "Connect banks") { Task { await connectBanks() } }
                .disabled(token.isEmpty || busy || connected)
            if let error { Text(error).foregroundStyle(.red).font(.footnote) }
        } footer: {
            Text("SimpleFIN Bridge is a paid read-only service (about $15 a year) that talks to your banks. It can't move money. You can also import CSV, OFX, QFX or QIF files instead.")
        }
        SwiftUI.Section { Button(connected ? "Next" : "Skip for now") { page = 3 } }
    }

    @ViewBuilder private var splitPicker: some View {
        SwiftUI.Section {
            ForEach(presets) { p in
                Button { split = p.id } label: {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(p.name.string).bold()
                            Text(p.about.string).font(.caption).foregroundStyle(.secondary)
                        }
                        Spacer()
                        if split == p.id { Image(systemName: "checkmark").foregroundStyle(.tint) }
                    }
                }
                .buttonStyle(.plain)
            }
        } footer: {
            Text("This sets your budgets and the automatic transfers the app walks you through under Automate your split.")
        }
        SwiftUI.Section { Button("Next") { saveSplit(); page = 4 }.bold() }
    }

    @ViewBuilder private var automatic: some View {
        SwiftUI.Section {
            Toggle("Update investment prices automatically", isOn: $autoPrices)
        } footer: {
            Text("Only ticker symbols are sent (to Stooq and CoinGecko), never amounts or account names.")
        }
        SwiftUI.Section("Currency") {
            Picker("Main currency", selection: $currency) {
                ForEach(["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "INR", "MXN", "BRL"], id: \.self) { Text($0) }
            }
        }
        SwiftUI.Section { Button("Start budgeting") { finish() }.bold() }
    }

    private func saveAbout() {
        var p = store.settings["profile"].dict.mapValues { $0.raw ?? NSNull() }
        p["state"] = state
        p["metro"] = city.hasPrefix("m:") ? String(city.dropFirst(2)) : city
        p["age"] = Int(age) ?? 0
        p["income"] = Int(((Double(income.filter { "0123456789.".contains($0) }) ?? 0) * 100).rounded())
        store.setSetting("profile", p)
    }

    private func saveSplit() {
        guard let p = presets.first(where: { $0.id == split }) else { return }
        store.setSetting("split", ["needs": p.needs.int, "wants": p.wants.int, "save": p.save.int])
    }

    private func connectBanks() async {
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
        store.offerBiometricsIfUseful()
        Task { await store.runAuto(force: true) }
    }
}
