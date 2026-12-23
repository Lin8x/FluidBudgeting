import SwiftUI
import UniformTypeIdentifiers

struct TransactionsView: View {
    @EnvironmentObject var store: Store
    @Environment(\.windowLayout) private var layout
    var filter: [String: Any] = [:]
    var title = "Transactions"
    @State private var q = ""
    @State private var editing: J?
    @State private var importing = false

    var body: some View {
        var args = filter
        args["q"] = q
        args["limit"] = 500
        // List and detail side by side when the window has room for two panes; a sheet otherwise.
        // The selection is kept either way, so resizing moves it between the two.
        return HStack(spacing: 0) {
            list(args)
            if layout.panes > 1 {
                Divider()
                Group {
                    if let t = editing {
                        TxnEditor(t: t, onDone: { editing = nil }).id(t.id)
                    } else {
                        ContentUnavailableView("Pick a transaction", systemImage: "list.bullet.rectangle", description: Text("Its category and details show here."))
                    }
                }
                .frame(minWidth: 300, idealWidth: 380, maxWidth: layout.panes > 2 ? 460 : 400)
            }
        }
        .searchable(text: $q)
        .navigationTitle(title)
        .toolbar {
            if filter.isEmpty {
                ToolbarItem(placement: .topBarLeading) {
                    Button { importing = true } label: { Image(systemName: "square.and.arrow.down") }.accessibilityLabel(Text("Import"))
                }
            }
        }
        .sheet(item: Binding(get: { layout.panes == 1 ? editing : nil }, set: { if layout.panes == 1 { editing = $0 } })) { TxnEditor(t: $0) }
        .sheet(isPresented: $importing) { ImportSheet() }
    }

    private func list(_ args: [String: Any]) -> some View {
        Query(cmd: "txns", args: args) { r in
            List {
                if r.items.array.isEmpty {
                    ContentUnavailableView("No transactions", systemImage: "tray", description: Text("Connect a bank or import a file."))
                }
                ForEach(r.items.array) { t in
                    Button { editing = t } label: { TxnRow(t: t) }.tint(.primary)
                        .listRowBackground(layout.panes > 1 && editing?.id == t.id ? Color.accentColor.opacity(0.14) : nil)
                        .contextMenu {
                            Button("Mark as random charge") { store.call("set_random", ["id": t.id, "value": "yes"]) }
                            Button("Mark as usual") { store.call("set_random", ["id": t.id, "value": "no"]) }
                            Button("Decide automatically") { store.call("set_random", ["id": t.id, "value": ""]) }
                        }
                }
                if r.total.int > Int64(r.items.array.count) {
                    Text("Showing \(r.items.array.count) of \(r.total.int)").font(.caption).foregroundStyle(.secondary)
                }
            }
        }
    }
}

/// Change one transaction's category, or move the whole vendor (past and future).
struct TxnEditor: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    let t: J
    /// Set when the editor sits in a pane beside the list instead of in a sheet.
    var onDone: (() -> Void)? = nil
    @State private var category = ""
    @State private var allFromVendor = true

    var body: some View {
        NavigationStack {
            Form {
                SwiftUI.Section {
                    LabeledContent("Payee", value: t.payee.string)
                    LabeledContent("Date", value: Fmt.date(t.date.string))
                    LabeledContent("Amount") { Money(minor: t.amount.int) }
                    if !t.memo.string.isEmpty { LabeledContent("Memo", value: t.memo.string) }
                }
                SwiftUI.Section {
                    Picker("Category", selection: $category) {
                        ForEach(store.call("list", ["kind": "category"]).array.sorted { $0.name.string < $1.name.string }) { c in
                            Text(c.name.string).tag(c.id)
                        }
                    }
                    Toggle("Apply to every \(t.vendor_name.string) payment", isOn: $allFromVendor)
                } footer: {
                    Text(allFromVendor ? "Moves the vendor to this category, including past and future payments." : "Only this payment changes.")
                }
            }
            .navigationTitle("Transaction")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(onDone == nil ? "Cancel" : "Close") { close() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        if allFromVendor {
                            store.call("move_vendor", ["vendor": t.vendor.string, "category": category])
                            store.call("set_txn_category", ["id": t.id, "category": ""])
                        } else {
                            store.call("set_txn_category", ["id": t.id, "category": category])
                        }
                        close()
                    }
                }
            }
            .onAppear { category = t.category_final.string }
        }
    }

    private func close() {
        if let onDone { onDone() } else { dismiss() }
    }
}

/// CSV, OFX, QFX or QIF from the Files app.
struct ImportSheet: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    @State private var account = ""
    @State private var picking = false
    @State private var result: String?

    var body: some View {
        NavigationStack {
            Form {
                Picker("Into account", selection: $account) {
                    ForEach(store.call("list", ["kind": "account"]).array) { Text($0.name.string).tag($0.id) }
                }
                Button("Choose file") { picking = true }.disabled(account.isEmpty)
                if let result { Text(result) }
            }
            .navigationTitle("Import")
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
            .fileImporter(isPresented: $picking, allowedContentTypes: [.commaSeparatedText, .plainText, .data]) { r in
                guard case let .success(url) = r, url.startAccessingSecurityScopedResource() else { return }
                defer { url.stopAccessingSecurityScopedResource() }
                guard let text = (try? String(contentsOf: url, encoding: .utf8)) ?? (try? String(contentsOf: url, encoding: .isoLatin1)) else {
                    result = "Couldn't read that file"
                    return
                }
                let res = store.call("import", ["account": account, "text": text])
                result = res.error ?? "Added \(res.added.int) transactions"
            }
        }
    }
}
