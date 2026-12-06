import SwiftUI
import UniformTypeIdentifiers

/// First run, built from the approved mockup in mockups/onboarding-motion: a live picture on top
/// and the step below. Welcome, Face ID or Touch ID, about you, bringing in money, the pay split,
/// a first goal, then done. Sample-data vaults get just the welcome and the finish.
struct OnboardingView: View {
    @EnvironmentObject var store: Store
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    enum Step: String { case welcome, unlock, about, connect, split, goal, done }

    @State private var index = 0
    @State private var forward = true
    @State private var busy = false
    // unlock (decided once, so turning it on doesn't remove the step you're on)
    @State private var offerBio: Bool?
    @State private var bioOn = false
    // about you
    @State private var state = ""
    @State private var city = ""
    @State private var age = ""
    @State private var household = "1"
    @State private var children = "0"
    @State private var income = ""
    @State private var ageError: String?
    @State private var preview = J(nil)
    // bring in your money
    @State private var via = "simplefin"
    @State private var token = ""
    @State private var connState = "idle"
    @State private var connError: String?
    @State private var imported: Int64 = 0
    @State private var picking = false
    // split
    @State private var split = "50_30_20"
    @State private var customNeeds = 55.0
    @State private var customWants = 25.0
    // goal
    @State private var goal = "emergency"
    @State private var goalTarget = ""
    // finish
    @State private var autoPrices = true
    @State private var currency = "USD"

    private var sample: Bool { store.settings["sample_data"].bool }
    private var steps: [Step] {
        if sample { return [.welcome, .done] }
        var list: [Step] = [.welcome]
        if offerBio ?? (store.biometricsAvailable && !store.biometricsEnabled) { list.append(.unlock) }
        list.append(contentsOf: [.about, .connect, .split, .goal, .done])
        return list
    }
    private var step: Step { steps[min(index, steps.count - 1)] }
    private var places: J { store.call("places") }
    private var presets: [J] { store.call("transfers").presets.array }
    private var spring: Animation? { reduceMotion ? nil : .spring(response: 0.4, dampingFraction: 0.78) }

    var body: some View {
        VStack(spacing: 0) {
            picture
                .frame(maxWidth: .infinity)
                .frame(height: 230)
                .background(LinearGradient(colors: [Color.accentColor.opacity(0.14), Color.green.opacity(0.10)], startPoint: .topLeading, endPoint: .bottomTrailing))
                .clipped()
                .accessibilityHidden(true)
            header
            ScrollView {
                VStack(alignment: .leading, spacing: 14) { content }
                    .padding(.horizontal, 20)
                    .padding(.vertical, 12)
                    .id(step)
                    .transition(reduceMotion ? .opacity : .asymmetric(insertion: .move(edge: forward ? .trailing : .leading).combined(with: .opacity), removal: .opacity))
            }
            .scrollDismissesKeyboard(.interactively)
            footer.padding(.horizontal, 20).padding(.bottom, 12)
        }
        .background(Color(.systemBackground))
        .onAppear(perform: loadProfile)
        .onChange(of: profileKey) { _, _ in preview = store.call("onboarding_preview", ["profile": profileValue()]) }
        .onChange(of: index) { _, _ in if step == .goal && goalTarget.isEmpty && goal != "none" { pickGoal(goal) } }
        .fileImporter(isPresented: $picking, allowedContentTypes: [.commaSeparatedText, .plainText, .data]) { importFile($0) }
        .simultaneousGesture(DragGesture(minimumDistance: 40).onEnded { v in
            if v.translation.width > 80, abs(v.translation.height) < 60 { back() }
        })
    }

    // MARK: header and footer

    private var header: some View {
        HStack(spacing: 10) {
            Button { back() } label: { Image(systemName: "chevron.left").frame(width: 32, height: 32) }
                .buttonStyle(.bordered)
                .opacity(index > 0 ? 1 : 0)
                .disabled(index == 0)
                .accessibilityLabel("Back")
            VStack(alignment: .leading, spacing: 4) {
                ProgressView(value: Double(index + 1), total: Double(steps.count))
                    .animation(spring, value: index)
                Text("Step \(index + 1) of \(steps.count) · \(title(step))").font(.caption).foregroundStyle(.secondary)
            }
            Button("Skip intro") { finish() }.font(.callout)
        }
        .padding(.horizontal, 20)
        .padding(.top, 12)
    }

    private func title(_ s: Step) -> String {
        switch s {
        case .welcome: return "Welcome"
        case .unlock: return store.biometryName
        case .about: return "About you"
        case .connect: return "Bring in your money"
        case .split: return "Split your pay"
        case .goal: return "First goal"
        case .done: return "All set"
        }
    }

    @ViewBuilder private var footer: some View {
        VStack(spacing: 6) {
            switch step {
            case .welcome:
                primary(sample ? "Take a look around" : "Let's set it up") { next() }
            case .unlock:
                if bioOn {
                    primary("Next") { next() }
                } else {
                    primary("Use \(store.biometryName)", disabled: busy) { Task { await enableBio() } }
                    Button("Not now") { UserDefaults.standard.set(true, forKey: "bioAsked"); next() }
                }
            case .about:
                primary("Next") { saveAbout() }
                Button("Skip for now") { next() }
            case .connect:
                primary("Next", disabled: via != "hand" && connState != "done") { next() }
                if via != "hand" && connState != "done" { Button("Skip for now") { next() } }
            case .split:
                primary("Use \(mix.needs)/\(mix.wants)/\(mix.save)") { saveSplit() }
            case .goal:
                primary(goal == "none" ? "Skip goals for now" : "Next") { saveGoal() }
            case .done:
                primary("Start budgeting") { finish() }
            }
        }
    }

    private func primary(_ label: String, disabled: Bool = false, action: @escaping () -> Void) -> some View {
        Button(action: action) { Text(label).bold().frame(maxWidth: .infinity, minHeight: 34) }
            .buttonStyle(.borderedProminent)
            .disabled(disabled)
    }

    // MARK: the step

    @ViewBuilder private var content: some View {
        switch step {
        case .welcome:
            badge("sparkles")
            Text("Welcome to FluidBudgeting").font(.title.bold())
            Text(sample ? "You're exploring with made-up sample data. Here's a quick look around before you dive in." : "A private budget that fills itself in. A minute of setup and it works for you from day one.")
                .foregroundStyle(.secondary)
            point("lock", "Locked and private.", "Everything is encrypted on your device. Nobody else, including us, can see it.")
            point("arrow.triangle.2.circlepath", "Keeps itself up to date.", "Connect your banks once and transactions, balances and prices refresh on their own.")
            point("target", "Tells you what to do next.", "Budgets, goals, a split like 50/30/20 and plain-language tips.")
        case .unlock:
            badge("faceid")
            Text("Unlock with \(store.biometryName)?").font(.title.bold())
            Text("Skip typing your passphrase next time. Your passphrase still works, and your data stays encrypted with it.").foregroundStyle(.secondary)
        case .about:
            badge("person")
            Text("About you").font(.title.bold())
            Text("Your city, age and income let FluidBudgeting check your salary, show local prices and suggest an investing mix. Watch what each answer unlocks. It stays on your device.")
                .foregroundStyle(.secondary)
            aboutForm
        case .connect:
            badge("building.columns")
            Text("Bring in your money").font(.title.bold())
            Text("Pick how transactions get into FluidBudgeting. You can add more ways later.").foregroundStyle(.secondary)
            choice("simplefin", "Connect your banks", "Automatic, every few hours, through SimpleFIN Bridge (about $15 a year, US and Canada).", "arrow.triangle.2.circlepath")
            choice("file", "Import a file", "A CSV, OFX, QFX or QIF export from your bank.", "square.and.arrow.down")
            choice("hand", "Add by hand", "Start empty and type what you spend.", "pencil")
            connectDetail
        case .split:
            badge("chart.pie")
            Text("How do you want to split your pay?").font(.title.bold())
            Text("This sets your budgets and the automatic transfers. Change it any time under Plan → Automate.").foregroundStyle(.secondary)
            ForEach(presets) { p in splitRow(p.id, p.name.string, p.about.string) }
            splitRow("custom", "Custom", "Set your own mix with sliders.")
            if split == "custom" {
                LabeledContent("Needs \(Int(customNeeds))%") { Slider(value: $customNeeds, in: 20...80, step: 5) }
                LabeledContent("Wants \(Int(min(customWants, 100 - customNeeds)))%") { Slider(value: $customWants, in: 0...max(100 - customNeeds, 1), step: 5) }
                LabeledContent("Save", value: "\(mix.save)%")
            }
        case .goal:
            badge("flag")
            Text("What are you saving for first?").font(.title.bold())
            Text("It becomes your first goal, and your savings point at it. Add more any time under Plan → Goals.").foregroundStyle(.secondary)
            FlowChips(items: Self.goals.map { ($0.id, $0.name, $0.icon) }, selected: goal) { pickGoal($0) }
            if goal != "none" {
                TextField("Target amount", text: $goalTarget).keyboardType(.decimalPad).textFieldStyle(.roundedBorder)
            }
        case .done:
            badge("checkmark")
            Text("You're all set").font(.title.bold())
            Text(sample ? "Switch to your own budget from Settings whenever you like." : "Two last settings, then you're in.").foregroundStyle(.secondary)
            if !sample {
                Toggle("Update investment prices automatically", isOn: $autoPrices)
                Text("Only ticker symbols are sent (to Stooq and CoinGecko), never amounts or account names.").font(.caption).foregroundStyle(.secondary)
                Picker("Main currency", selection: $currency) {
                    ForEach(["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "INR", "MXN", "BRL"], id: \.self) { Text($0) }
                }
            }
        }
    }

    private func badge(_ symbol: String) -> some View {
        Image(systemName: symbol).font(.title2).foregroundStyle(.tint)
            .frame(width: 52, height: 52)
            .background(Color.accentColor.opacity(0.12), in: RoundedRectangle(cornerRadius: 14))
    }

    private func point(_ symbol: String, _ bold: String, _ text: String) -> some View {
        HStack(alignment: .top, spacing: 12) {
            Image(systemName: symbol).foregroundStyle(.tint).frame(width: 34, height: 34)
                .background(Color.accentColor.opacity(0.12), in: RoundedRectangle(cornerRadius: 9))
            (Text(bold).bold() + Text(" " + text))
        }
    }

    private func choice(_ id: String, _ name: String, _ about: String, _ symbol: String) -> some View {
        Button {
            withAnimation(spring) { via = id; connState = "idle"; connError = nil }
        } label: {
            HStack(spacing: 10) {
                Image(systemName: via == id ? "largecircle.fill.circle" : "circle").foregroundStyle(.tint)
                VStack(alignment: .leading, spacing: 2) {
                    Text(name).bold()
                    Text(about).font(.caption).foregroundStyle(.secondary)
                }
                Spacer()
                Image(systemName: symbol).foregroundStyle(.tint)
            }
            .padding(12)
            .background(via == id ? Color.accentColor.opacity(0.12) : Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).stroke(via == id ? Color.accentColor : .clear, lineWidth: 1.5))
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(via == id ? .isSelected : [])
    }

    private func splitRow(_ id: String, _ name: String, _ about: String) -> some View {
        Button {
            withAnimation(spring) { split = id }
        } label: {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text(name).bold()
                    Text(about).font(.caption).foregroundStyle(.secondary)
                }
                Spacer()
                if split == id { Image(systemName: "checkmark").foregroundStyle(.tint) }
            }
            .padding(12)
            .background(split == id ? Color.accentColor.opacity(0.12) : Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(split == id ? .isSelected : [])
    }

    @ViewBuilder private var aboutForm: some View {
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
        HStack {
            TextField("Age", text: $age).keyboardType(.numberPad)
            TextField("Household", text: $household).keyboardType(.numberPad)
            TextField("Children", text: $children).keyboardType(.numberPad)
        }
        .textFieldStyle(.roundedBorder)
        if let ageError { Text(ageError).font(.footnote).foregroundStyle(.red) }
        TextField("Yearly income before tax", text: $income).keyboardType(.decimalPad).textFieldStyle(.roundedBorder)
        Text("Stored encrypted on your device and only synced to your own devices.").font(.caption).foregroundStyle(.secondary)
    }

    @ViewBuilder private var connectDetail: some View {
        if connState == "done" {
            Label(via == "file" ? "Imported \(imported) transactions." : "Connected. Transactions keep syncing in the background.", systemImage: "checkmark.circle.fill")
                .foregroundStyle(.green)
        } else if via == "simplefin" {
            Link("Get a SimpleFIN setup token", destination: URL(string: "https://beta-bridge.simplefin.org/")!)
            TextField("Paste setup token", text: $token, axis: .vertical).font(.callout.monospaced()).lineLimit(3).textFieldStyle(.roundedBorder)
            Button {
                Task { await connectBanks() }
            } label: {
                if connState == "busy" { ProgressView() } else { Text("Connect") }
            }
            .buttonStyle(.bordered)
            .disabled(token.isEmpty || connState == "busy")
        } else if via == "file" {
            Button { picking = true } label: { Label("Choose a bank file", systemImage: "doc.badge.plus") }.buttonStyle(.bordered)
        } else {
            Text("You'll start empty. Add accounts under Wealth → Accounts. You can connect banks later.").font(.callout).foregroundStyle(.secondary)
        }
        if let connError {
            Label(connError, systemImage: "exclamationmark.triangle.fill").font(.footnote).foregroundStyle(.red)
                .transition(.opacity)
        }
    }

    // MARK: the picture

    @ViewBuilder private var picture: some View {
        switch step {
        case .welcome: WelcomeArt(reduceMotion: reduceMotion)
        case .unlock:
            ZStack {
                RoundedRectangle(cornerRadius: 36).fill(Color(.systemBackground)).frame(width: 140, height: 140).shadow(color: .black.opacity(0.12), radius: 16, y: 8)
                Image(systemName: bioOn ? "checkmark.circle" : "faceid").font(.system(size: 72)).foregroundStyle(bioOn ? Color.green : Color.accentColor)
                    .symbolEffect(.bounce, value: bioOn)
            }
        case .about: aboutPicture
        case .connect:
            HStack(spacing: 10) {
                node(via == "file" ? "doc" : via == "hand" ? "pencil" : "building.columns")
                Lane(active: connState == "busy", reduceMotion: reduceMotion)
                node("lock")
                Lane(active: connState == "busy", reduceMotion: reduceMotion)
                node(connState == "done" ? "checkmark" : "iphone", good: connState == "done")
            }
            .padding(.horizontal, 30)
        case .split: splitPicture
        case .goal: goalPicture
        case .done:
            VStack(spacing: 12) {
                DoneCheck(reduceMotion: reduceMotion)
                Text(summary).font(.footnote).foregroundStyle(.secondary).multilineTextAlignment(.center).padding(.horizontal)
            }
        }
    }

    private func node(_ symbol: String, good: Bool = false) -> some View {
        Image(systemName: symbol).font(.title2).foregroundStyle(good ? Color.green : Color.accentColor)
            .frame(width: 58, height: 58)
            .background(Color(.systemBackground), in: RoundedRectangle(cornerRadius: 16))
            .shadow(color: .black.opacity(0.1), radius: 10, y: 4)
    }

    @ViewBuilder private var aboutPicture: some View {
        VStack(spacing: 10) {
            previewCard("chart.bar", "Salary check", preview.salary.isNil ? "Add your income to compare" : verdict(preview.salary.verdict.string),
                        preview.salary.isNil ? nil : "about \(Fmt.money(preview.take_home.int)) a month after tax", on: !preview.salary.isNil)
            previewCard("house", "Local prices", preview.rent.isNil ? "Pick your city" : "\(Fmt.money(preview.rent.int)) a month",
                        preview.rent.isNil ? nil : "typical rent in \(preview.place.string)", on: !preview.rent.isNil)
        }
        .padding(.horizontal, 24)
        .animation(spring, value: preview)
    }

    private func verdict(_ v: String) -> String {
        ["comfortable": "Comfortable here", "okay": "Enough to live here", "tight": "Tight here", "short": "Short for this area"][v] ?? v
    }

    private func previewCard(_ symbol: String, _ label: String, _ value: String, _ sub: String?, on: Bool) -> some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).foregroundStyle(.tint).frame(width: 36, height: 36).background(Color.accentColor.opacity(0.12), in: RoundedRectangle(cornerRadius: 10))
            VStack(alignment: .leading, spacing: 1) {
                Text(label).font(.caption).foregroundStyle(.secondary)
                Text(value).bold().contentTransition(.numericText())
                if let sub { Text(sub).font(.caption).foregroundStyle(.secondary) }
            }
            Spacer()
        }
        .padding(12)
        .background(Color(.systemBackground), in: RoundedRectangle(cornerRadius: 14))
        .shadow(color: .black.opacity(0.1), radius: 10, y: 4)
        .opacity(on ? 1 : 0.55)
    }

    private var takeHome: Int64 { preview.take_home.int }
    private var mix: (needs: Int, wants: Int, save: Int) {
        if split == "custom" {
            let n = Int(customNeeds), w = min(Int(customWants), 100 - n)
            return (n, w, 100 - n - w)
        }
        guard let p = presets.first(where: { $0.id == split }) else { return (50, 30, 20) }
        return (Int(p.needs.int), Int(p.wants.int), Int(p.save.int))
    }

    @ViewBuilder private var splitPicture: some View {
        let m = mix
        VStack(spacing: 12) {
            if takeHome > 0 { Text("Your take-home is about \(Fmt.money(takeHome)) a month").font(.callout).foregroundStyle(.secondary) }
            GeometryReader { g in
                HStack(spacing: 3) {
                    ForEach(Array([(m.needs, Color.blue), (m.wants, Color.orange), (m.save, Color.teal)].enumerated()), id: \.offset) { _, part in
                        part.1.frame(width: max(0, (g.size.width - 6) * CGFloat(part.0) / 100))
                            .overlay(Text(part.0 >= 12 ? "\(part.0)%" : "").font(.caption.bold()).foregroundStyle(.white))
                    }
                }
                .clipShape(RoundedRectangle(cornerRadius: 12))
            }
            .frame(height: 50)
            if takeHome > 0 {
                HStack {
                    ForEach(Array([("Needs", m.needs), ("Wants", m.wants), ("Save", m.save)].enumerated()), id: \.offset) { _, x in
                        VStack {
                            Text(x.0).font(.caption).foregroundStyle(.secondary)
                            Text(Fmt.money(takeHome * Int64(x.1) / 100)).bold().contentTransition(.numericText())
                        }
                        .frame(maxWidth: .infinity)
                    }
                }
            }
        }
        .padding(.horizontal, 24)
        .animation(spring, value: split)
        .animation(spring, value: customNeeds)
        .animation(spring, value: customWants)
    }

    private var targetMinor: Int64 { Int64(((Double(goalTarget.filter { "0123456789.".contains($0) }) ?? 0) * 100).rounded()) }
    private var saveMonthly: Int64 { takeHome * Int64(mix.save) / 100 }
    private var months: Int { saveMonthly > 0 && targetMinor > 0 ? max(1, Int((Double(targetMinor) / Double(saveMonthly)).rounded(.up))) : 0 }

    @ViewBuilder private var goalPicture: some View {
        VStack(spacing: 8) {
            ZStack {
                Circle().stroke(Color.secondary.opacity(0.2), lineWidth: 14)
                Circle().trim(from: 0, to: months > 0 ? min(1, 12 / CGFloat(months)) : 0)
                    .stroke(Color.teal, style: StrokeStyle(lineWidth: 14, lineCap: .round))
                    .rotationEffect(.degrees(-90))
                VStack(spacing: 0) {
                    if goal == "none" { Text("No goal yet").foregroundStyle(.secondary) }
                    else if months > 0 {
                        Text("\(months) months").font(.title3.bold()).contentTransition(.numericText())
                        Text("to \(Fmt.money(targetMinor))").font(.caption).foregroundStyle(.secondary)
                    }
                    else { Text(Fmt.money(targetMinor)).font(.title3.bold()) }
                }
            }
            .frame(width: 150, height: 150)
            .animation(reduceMotion ? nil : .easeOut(duration: 0.9), value: months)
            Text(goal == "none" ? "Add goals any time under Plan → Goals." : months > 0 ? "Saving \(Fmt.money(saveMonthly)) a month gets you there." : "Add your income on About you to see when you'd get there.")
                .font(.caption).foregroundStyle(.secondary).multilineTextAlignment(.center).padding(.horizontal)
        }
    }

    private var summary: String {
        if sample { return "Sample data loaded" }
        var s: [String] = []
        if bioOn { s.append("\(store.biometryName) on") }
        if connState == "done" { s.append(via == "file" ? "\(imported) transactions imported" : "Banks connected") }
        s.append("\(mix.needs)/\(mix.wants)/\(mix.save) split")
        if goal != "none", targetMinor > 0, let g = Self.goals.first(where: { $0.id == goal }) { s.append("\(g.name) goal") }
        if !preview.place.string.isEmpty { s.append(preview.place.string) }
        return s.joined(separator: " · ")
    }

    // MARK: actions

    private func next() {
        forward = true
        if index >= steps.count - 1 { return finish() }
        withAnimation(spring) { index += 1 }
    }

    private func back() {
        guard index > 0 else { return }
        forward = false
        withAnimation(spring) { index -= 1 }
    }

    private func enableBio() async {
        busy = true
        defer { busy = false; UserDefaults.standard.set(true, forKey: "bioAsked") }
        do {
            try await store.enableBiometrics()
            withAnimation(spring) { bioOn = true }
            try? await Task.sleep(for: .seconds(1))
            if step == .unlock { next() }
        } catch {
            store.show(describe(error))
        }
    }

    private func loadProfile() {
        if offerBio == nil { offerBio = store.biometricsAvailable && !store.biometricsEnabled }
        let p = store.settings["profile"]
        state = p.state.string
        city = p.metro.string.isEmpty ? "" : "m:" + p.metro.string
        if p.age.int > 0 { age = String(p.age.int) }
        if p.household.int > 0 { household = String(p.household.int) }
        children = String(p.children.int)
        if p.income.int > 0 { income = String(p.income.int / 100) }
        currency = store.settings["currency"].string.isEmpty ? "USD" : store.settings["currency"].string
        autoPrices = store.settings["auto_prices"].isNil ? true : store.settings["auto_prices"].bool
        preview = store.call("onboarding_preview", ["profile": profileValue()])
    }

    private var profileKey: String { [state, city, age, household, children, income].joined(separator: "|") }

    private func cities(in st: String) -> [J] { places.cities.array.filter { $0.state.string == st } }

    private func profileValue() -> [String: Any] {
        var p = store.settings["profile"].dict.mapValues { $0.raw ?? NSNull() }
        p["state"] = state
        p["metro"] = city.hasPrefix("m:") ? String(city.dropFirst(2)) : city
        p["age"] = Int(age) ?? 0
        p["household"] = max(1, Int(household) ?? 1)
        p["children"] = max(0, Int(children) ?? 0)
        p["income"] = Int(((Double(income.filter { "0123456789.".contains($0) }) ?? 0) * 100).rounded())
        return p
    }

    private func saveAbout() {
        if !age.isEmpty, (Int(age) ?? 0) < 14 || (Int(age) ?? 0) > 110 {
            withAnimation(spring) { ageError = "Enter an age from 14 to 110." }
            return
        }
        ageError = nil
        store.setSetting("profile", profileValue())
        next()
    }

    private func connectBanks() async {
        connState = "busy"
        do {
            try await Automation.connectSimplefin(store, setupToken: token)
            token = ""
            connError = nil
            withAnimation(spring) { connState = "done" }
        } catch {
            withAnimation(spring) { connError = describe(error); connState = "error" }
        }
    }

    private func importFile(_ r: Result<URL, Error>) {
        guard case let .success(url) = r, url.startAccessingSecurityScopedResource() else { return }
        defer { url.stopAccessingSecurityScopedResource() }
        guard let text = (try? String(contentsOf: url, encoding: .utf8)) ?? (try? String(contentsOf: url, encoding: .isoLatin1)) else {
            connError = "Couldn't read that file"
            return
        }
        let acc = store.call("put", ["kind": "account", "value": ["name": url.deletingPathExtension().lastPathComponent, "kind": "checking", "currency": Fmt.currency] as [String: Any]])
        let res = store.call("import", ["account": acc.id, "text": text])
        if let e = res.error {
            withAnimation(spring) { connError = e; connState = "error" }
        } else {
            imported = res.added.int
            connError = nil
            withAnimation(spring) { connState = "done" }
        }
    }

    private func saveSplit() {
        let m = mix
        store.setSetting("split", ["needs": m.needs, "wants": m.wants, "save": m.save])
        next()
    }

    static let goals: [(id: String, name: String, icon: String, kind: String)] = [
        ("emergency", "Emergency fund", "cross.case", "save"),
        ("card", "Pay off cards", "creditcard", "pay_off"),
        ("house", "House down payment", "house", "save"),
        ("trip", "A trip", "airplane", "save"),
        ("retire", "Retirement boost", "chart.line.uptrend.xyaxis", "invest"),
        ("none", "Nothing yet", "xmark", ""),
    ]

    private func pickGoal(_ id: String) {
        withAnimation(spring) { goal = id }
        let needs = takeHome * Int64(mix.needs) / 100
        let debt = store.call("debts").total.int
        let incomeMinor = Int64(((Double(income.filter { "0123456789.".contains($0) }) ?? 0) * 100).rounded())
        let suggestions: [String: Int64] = [
            "emergency": needs > 0 ? needs * 3 : 500_000,
            "card": debt,
            "house": 4_000_000,
            "trip": 300_000,
            "retire": incomeMinor > 0 ? incomeMinor : 1_000_000,
        ]
        let v = suggestions[id] ?? 0
        let rounded = (v / 10_000) * 10_000
        goalTarget = v > 0 ? String((rounded > 0 ? rounded : v) / 100) : ""
    }

    private func saveGoal() {
        if let g = Self.goals.first(where: { $0.id == goal }), !g.kind.isEmpty, targetMinor > 0 {
            var value: [String: Any] = ["name": g.name, "kind": g.kind, "target": targetMinor, "created": Fmt.today, "category": "", "account": "", "cut_pct": 0, "due": ""]
            if g.kind == "pay_off" { value["start"] = max(store.call("debts").total.int, targetMinor) }
            store.call("put", ["kind": "goal", "value": value])
        }
        next()
    }

    private func finish() {
        if !sample {
            store.setSetting("auto_prices", autoPrices)
            store.setSetting("currency", currency)
        }
        store.onboarding = false
        store.offerBiometricsIfUseful()
        Task { await store.runAuto(force: true) }
    }
}

/// The welcome picture: three bars rise out of a gently moving "fluid".
private struct WelcomeArt: View {
    let reduceMotion: Bool
    @State private var up = false

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: reduceMotion)) { ctx in
            let phase = reduceMotion ? 0 : ctx.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 6) / 6
            ZStack(alignment: .bottom) {
                RoundedRectangle(cornerRadius: 24).fill(Color(.systemBackground))
                HStack(alignment: .bottom, spacing: 18) {
                    ForEach(Array([0.45, 0.65, 0.85].enumerated()), id: \.offset) { i, h in
                        RoundedRectangle(cornerRadius: 7).fill(Color.accentColor)
                            .frame(width: 34, height: up ? 150 * h : 0)
                            .animation(reduceMotion ? nil : .spring(response: 0.6, dampingFraction: 0.65).delay(Double(i) * 0.12), value: up)
                    }
                }
                .padding(.bottom, 18)
                Wave(phase: phase).fill(Color.green.opacity(0.75)).frame(height: 44)
            }
            .clipShape(RoundedRectangle(cornerRadius: 24))
            .frame(width: 260, height: 180)
            .shadow(color: .black.opacity(0.12), radius: 20, y: 10)
        }
        .onAppear { up = true }
    }
}

private struct Wave: Shape {
    var phase: Double
    func path(in r: CGRect) -> Path {
        var p = Path()
        p.move(to: CGPoint(x: 0, y: r.height))
        for x in stride(from: 0, through: r.width, by: 4) {
            let y = 10 + 6 * sin((Double(x) / Double(r.width)) * 2 * .pi * 2 + phase * 2 * .pi)
            p.addLine(to: CGPoint(x: x, y: y))
        }
        p.addLine(to: CGPoint(x: r.width, y: r.height))
        p.closeSubpath()
        return p
    }
}

/// A lane between two nodes; dots travel along it while something is happening.
private struct Lane: View {
    let active: Bool
    let reduceMotion: Bool
    var body: some View {
        TimelineView(.animation(paused: !active || reduceMotion)) { ctx in
            GeometryReader { g in
                let t = ctx.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 1.1) / 1.1
                ZStack(alignment: .leading) {
                    Capsule().fill(Color.secondary.opacity(0.3)).frame(height: 2)
                    if active {
                        ForEach(0..<3, id: \.self) { i in
                            Capsule().fill(Color.accentColor).frame(width: 14, height: 5)
                                .offset(x: CGFloat((t + Double(i) / 3).truncatingRemainder(dividingBy: 1)) * g.size.width - 7)
                        }
                    }
                }
                .frame(height: g.size.height)
            }
            .frame(height: 8)
        }
    }
}

/// The finish: a circle pops in and a check draws itself.
private struct DoneCheck: View {
    let reduceMotion: Bool
    @State private var drawn = false
    var body: some View {
        ZStack {
            Circle().fill(Color.green.opacity(0.15)).scaleEffect(drawn ? 1 : 0.6)
            Path { p in
                p.move(to: CGPoint(x: 30, y: 52)); p.addLine(to: CGPoint(x: 44, y: 66)); p.addLine(to: CGPoint(x: 71, y: 36))
            }
            .trim(from: 0, to: drawn ? 1 : 0)
            .stroke(Color.green, style: StrokeStyle(lineWidth: 7, lineCap: .round, lineJoin: .round))
            .frame(width: 100, height: 100)
        }
        .frame(width: 110, height: 110)
        .onAppear {
            if reduceMotion { drawn = true } else { withAnimation(.spring(response: 0.5, dampingFraction: 0.6).delay(0.15)) { drawn = true } }
        }
        .sensoryFeedback(.success, trigger: drawn)
    }
}

/// Goal choices as wrapping chips.
private struct FlowChips: View {
    let items: [(String, String, String)]
    let selected: String
    let pick: (String) -> Void
    var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 150), spacing: 8)], alignment: .leading, spacing: 8) {
            ForEach(items, id: \.0) { item in
                Button { pick(item.0) } label: {
                    Label(item.1, systemImage: item.2).frame(maxWidth: .infinity, minHeight: 36).font(.callout)
                }
                .buttonStyle(.bordered)
                .tint(selected == item.0 ? .accentColor : .secondary)
                .accessibilityAddTraits(selected == item.0 ? .isSelected : [])
            }
        }
    }
}
