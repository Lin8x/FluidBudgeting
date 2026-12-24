import SwiftUI

/// About you: used for salary checks, taxes, local inflation, standards and benefits.
struct ProfileSettings: View {
    @EnvironmentObject var store: Store
    @State private var p: [String: Any] = [:]
    @State private var income = ""
    @State private var loaded = false
    @State private var geo = J(nil)

    private func text(_ k: String) -> Binding<String> {
        Binding(get: { p[k] as? String ?? "" }, set: { p[k] = $0 })
    }
    private func num(_ k: String) -> Binding<Int> {
        Binding(get: { (p[k] as? NSNumber)?.intValue ?? 0 }, set: { p[k] = $0 })
    }
    private func flag(_ k: String) -> Binding<Bool> {
        Binding(get: { (p[k] as? NSNumber)?.boolValue ?? false }, set: { p[k] = $0 })
    }

    var body: some View {
        Form {
            SwiftUI.Section("Picture") { AvatarPicker() }
            SwiftUI.Section {
                TextField("Job title", text: text("job_title"))
                Picker("State", selection: text("state")) {
                    Text("Choose").tag("")
                    ForEach(geo.states.array, id: \.code.string) { s in Text(s.name.string).tag(s.code.string) }
                }
                Picker("Metro area", selection: text("metro")) {
                    Text("Elsewhere in the state").tag("")
                    ForEach(geo.metros.array.filter { $0.state.string == (p["state"] as? String ?? "") }) { m in Text(m.name.string).tag(m.id) }
                }
                Stepper("People in household: \(max(1, num("household").wrappedValue))", value: num("household"), in: 1...20)
                Stepper("Children under 18: \(num("children").wrappedValue)", value: num("children"), in: 0...15)
                Stepper("Age: \(num("age").wrappedValue)", value: num("age"), in: 0...120)
                TextField("Yearly income before tax (blank: from deposits)", text: $income).keyboardType(.numberPad)
                Picker("Tax filing", selection: text("filing")) {
                    Text("Work it out").tag("")
                    Text("Single or head of household").tag("single")
                    Text("Married filing jointly").tag("married")
                }
            }
            SwiftUI.Section {
                Toggle("Employed", isOn: flag("employed"))
                Toggle("Self-employed", isOn: flag("self_employed"))
                Toggle("Student", isOn: flag("student"))
                Toggle("Own my home", isOn: flag("homeowner"))
                Toggle("Buying my first home", isOn: flag("first_home_buyer"))
                Toggle("Have health insurance", isOn: flag("has_health_insurance"))
                Toggle("Veteran", isOn: flag("veteran"))
                Toggle("Disability", isOn: flag("disability"))
                Toggle("Pregnant or new parent", isOn: flag("pregnant"))
            } footer: { Text("Stored encrypted on your device and only synced to your own devices.") }
            Button("Save") {
                var v = p
                v["income"] = Int64((Double(income.filter { "0123456789.".contains($0) }) ?? 0) * 100)
                store.setSetting("profile", v)
                store.show("Saved")
            }
        }
        .navigationTitle("Your profile")
        .onAppear {
            guard !loaded else { return }
            loaded = true
            geo = store.call("economy")
            p = (store.settings["profile"].raw as? [String: Any]) ?? [:]
            let inc = (p["income"] as? NSNumber)?.int64Value ?? 0
            income = inc > 0 ? String(inc / 100) : ""
        }
    }
}

/// Every feature can be turned off; the data stays.
struct FeatureSettings: View {
    @EnvironmentObject var store: Store

    var body: some View {
        Form {
            SwiftUI.Section {
                ForEach(store.call("features").array) { f in
                    Toggle(f.label.string, isOn: Binding(get: { f.on.bool }, set: { store.call("set_feature", ["id": f.id, "on": $0]) }))
                }
            } footer: { Text("Turn off anything you don't use. Your data stays; it's just hidden.") }
            SwiftUI.Section {
                Toggle("Count random charges", isOn: Binding(get: { store.settings["include_random"].isNil || store.settings["include_random"].bool },
                                                             set: { store.setSetting("include_random", $0) }))
                Picker("Emergency fund size", selection: Binding(get: { Int(store.settings["standards"]["emergency_months"].int) },
                                                                set: { store.setSetting("standards", ["emergency_months": $0]) })) {
                    Text("Automatic").tag(0)
                    ForEach([1, 2, 3, 4, 6, 9, 12], id: \.self) { Text("\($0) months").tag($0) }
                }
                Button("Create budgets from the standards") {
                    let n = store.call("apply_standards").added.int
                    store.show(n > 0 ? "Added \(n) budgets" : "Your budgets already cover the standards")
                }
                if !store.settings["dismissed_tips"].array.isEmpty {
                    Button("Show hidden tips again") { store.setSetting("dismissed_tips", [String]()) }
                }
            } header: { Text("Fine-tuning") } footer: {
                Text("Random charges are one-offs far above what you usually pay a vendor. Automatic emergency fund size picks 3 to 6 months from your job, household and income.")
            }
        }
        .navigationTitle("Features")
    }
}

/// Vendors whose payments never appear in the decoy.
struct DecoyVendorsView: View {
    @EnvironmentObject var store: Store
    @State private var excluded: Set<String> = []
    @State private var vendors: [J] = []
    @State private var q = ""

    var body: some View {
        List {
            ForEach(vendors.filter { q.isEmpty || $0.name.string.localizedCaseInsensitiveContains(q) }, id: \.vendor.string) { v in
                Toggle(v.name.string, isOn: Binding(get: { excluded.contains(v.vendor.string) }, set: { on in
                    if on { excluded.insert(v.vendor.string) } else { excluded.remove(v.vendor.string) }
                    store.setSetting("decoy_exclude", Array(excluded))
                }))
            }
        }
        .searchable(text: $q)
        .navigationTitle("Hide from decoy")
        .onAppear {
            let r = store.call("decoy_vendors")
            vendors = r.vendors.array
            excluded = Set(r.excluded.array.map(\.string))
        }
    }
}
