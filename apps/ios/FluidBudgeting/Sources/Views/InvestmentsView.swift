import Charts
import SwiftUI

struct InvestmentsView: View {
    @EnvironmentObject var store: Store
    @State private var editing: J?
    @State private var adding = false
    @State private var busy = false
    /// Accounts to look at, as JSON; empty means all of them.
    @AppStorage("investScope") private var scopeJSON = "[]"
    @State private var news = J(nil)
    @State private var newsError: String?

    private var scope: [String] { (try? JSONDecoder().decode([String].self, from: Data(scopeJSON.utf8))) ?? [] }
    private func setScope(_ ids: [String]) { scopeJSON = (try? String(data: JSONEncoder().encode(ids), encoding: .utf8) ?? "[]") ?? "[]" }
    private func on(_ f: String) -> Bool { let v = store.settings["features"][f]; return v.isNil || v.bool }

    var body: some View {
        Query(cmd: "invest", args: ["accounts": scope]) { a in
            List {
                SwiftUI.Section {
                    LabeledContent("Market value") { Money(minor: a.total.int).bold() }
                    if !a.gain.isNil {
                        LabeledContent("Gain") {
                            Text(Fmt.money(a.gain.int, sign: true) + " (\(Fmt.percent(a.gain_pct.double)))")
                                .foregroundStyle(a.gain.int >= 0 ? Color.good : Color.bad).monospacedDigit()
                        }
                    }
                    if !a.fee.isNil {
                        LabeledContent("Fund fees") { Text(String(format: "%.2f%% · %@ a year", a.fee.double, Fmt.money(a.fee_yearly.int))).monospacedDigit() }
                    }
                } header: {
                    Text(scope.isEmpty ? "All accounts" : a.accounts.array.map(\.name.string).joined(separator: ", "))
                } footer: {
                    let at = store.settings.prices_at.double
                    if at > 0 {
                        Text("Prices updated \(Date(timeIntervalSince1970: at / 1000).formatted(.relative(presentation: .named))). They refresh on their own every hour.")
                    }
                }
                if !a.insights.array.isEmpty {
                    SwiftUI.Section("What stands out") {
                        ForEach(Array(a.insights.array.enumerated()), id: \.offset) { _, s in md(s.string).font(.subheadline) }
                    }
                }
                if a.accounts.array.count > 1 {
                    SwiftUI.Section("Accounts") {
                        ForEach(a.accounts.array) { acc in
                            Button { setScope([acc.id.string]) } label: {
                                HStack {
                                    VStack(alignment: .leading) {
                                        Text(acc.name.string)
                                        Text("\(acc.share.double.formatted())% · top \(acc.top.string)").font(.caption).foregroundStyle(.secondary)
                                    }
                                    Spacer()
                                    VStack(alignment: .trailing) {
                                        Money(minor: acc.value.int)
                                        if !acc.gain.isNil {
                                            Text(Fmt.money(acc.gain.int, sign: true)).font(.caption).monospacedDigit()
                                                .foregroundStyle(acc.gain.int >= 0 ? Color.good : Color.bad)
                                        }
                                    }
                                }
                            }
                            .tint(.primary)
                        }
                    }
                }
                if !a.ideas.array.isEmpty {
                    SwiftUI.Section {
                        ForEach(a.ideas.array) { i in
                            VStack(alignment: .leading, spacing: 3) {
                                Text(i.title.string).bold().foregroundStyle(i.tone.string == "bad" ? Color.bad : .primary)
                                md(i.detail.string).font(.subheadline).foregroundStyle(.secondary)
                            }
                            .swipeActions { Button("Dismiss") { store.call("dismiss_tip", ["id": "idea:" + i.id.string]) } }
                        }
                    } header: { Text("Ideas") } footer: { Text("General education based on common rules of thumb, not financial advice.") }
                }
                SwiftUI.Section("Holdings") {
                    ForEach(a.holdings.array) { h in
                        Button { editing = store.call("list", ["kind": "holding"]).array.first { $0.id.string == h.id.string } } label: {
                            HStack {
                                VStack(alignment: .leading) {
                                    Text(h.symbol.string).bold()
                                    Text(a.accounts.array.count > 1 ? "\(h.account_name.string) · \(h.weight.double.formatted())%" : "\(h.weight.double.formatted())% of this account")
                                        .font(.caption).foregroundStyle(.secondary)
                                }
                                Spacer()
                                VStack(alignment: .trailing) {
                                    Money(minor: h.value.int)
                                    if !h.gain.isNil {
                                        Text("\(Fmt.money(h.gain.int, sign: true)) (\(Fmt.percent(h.gain_pct.double)))").font(.caption).monospacedDigit()
                                            .foregroundStyle(h.gain.int >= 0 ? Color.good : Color.bad)
                                    }
                                }
                            }
                        }
                        .tint(.primary)
                    }
                }
                SwiftUI.Section {
                    if !on("market_news") {
                        Text("See this week's headlines for your biggest holdings. Turning this on sends your ticker symbols (never amounts) to Google News.")
                            .font(.subheadline).foregroundStyle(.secondary)
                        Button("Turn on headlines") { store.call("set_feature", ["id": "market_news", "on": true]); Task { await loadNews() } }
                    } else if let e = newsError {
                        Text(e).foregroundStyle(.secondary)
                    } else if news.isNil {
                        ProgressView().task { await loadNews() }
                    } else {
                        ForEach(Array(news.symbols.array.enumerated()), id: \.offset) { _, g in
                            VStack(alignment: .leading, spacing: 6) {
                                md(g.read.string).font(.subheadline.weight(.semibold))
                                ForEach(Array(g.items.array.enumerated()), id: \.offset) { _, it in
                                    if let url = URL(string: it.link.string) {
                                        Link(destination: url) {
                                            VStack(alignment: .leading, spacing: 1) {
                                                Text(it.title.string).font(.subheadline).multilineTextAlignment(.leading)
                                                Text(it.source.string).font(.caption).foregroundStyle(.secondary)
                                            }
                                        }
                                        .tint(.primary)
                                        .buttonStyle(.borderless)
                                    }
                                }
                            }
                        }
                    }
                } header: { Text("News about what you own") } footer: {
                    if on("market_news") { Text("Headlines from Google News. Only ticker symbols are sent.") }
                }
            }
            .refreshable { await refresh(); news = J(nil) }
        }
        .navigationTitle("Investments")
        .toolbar {
            ToolbarItem(placement: .topBarLeading) {
                Menu {
                    Button { setScope([]) } label: { if scope.isEmpty { Label("All accounts", systemImage: "checkmark") } else { Text("All accounts") } }
                    ForEach(store.call("list", ["kind": "account"]).array.filter { ["investment", "retirement", "crypto"].contains($0.kind.string) }) { acc in
                        Button {
                            let id = acc.id.string
                            setScope(scope.contains(id) ? scope.filter { $0 != id } : scope + [id])
                        } label: { if scope.contains(acc.id.string) { Label(acc.name.string, systemImage: "checkmark") } else { Text(acc.name.string) } }
                    }
                } label: { Image(systemName: "line.3.horizontal.decrease.circle") }
                .accessibilityLabel(Text("Accounts to look at"))
            }
            ToolbarItem(placement: .primaryAction) {
                Button { adding = true } label: { Image(systemName: "plus") }.accessibilityLabel(Text("Add holding"))
            }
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

    private func loadNews() async {
        newsError = nil
        var feeds: [[String: Any]] = []
        let reqs = store.call("news_requests").array
        for q in reqs {
            if let r = try? await Automation.http(q.url.string), r.status == 200 { feeds.append(["symbol": q.symbol.string, "body": r.body]) }
        }
        if feeds.isEmpty && !reqs.isEmpty { newsError = "Couldn't reach Google News. Try again later."; return }
        news = store.call("news_digest", ["feeds": feeds])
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
