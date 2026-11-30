import SwiftUI
import UIKit

@MainActor
enum LinkedApps {
    /// Open the bank's app if it's installed, otherwise its website.
    static func open(_ s: Store, id: String) {
        guard let l = s.call("list", ["kind": "link"]).array.first(where: { $0.id == id }) else { return }
        open(l)
    }

    static func open(_ l: J) {
        let web = URL(string: l.web.string).flatMap { $0.scheme == "https" ? $0 : nil }
        if let app = URL(string: l.ios.string), !l.ios.string.isEmpty {
            UIApplication.shared.open(app) { ok in
                if !ok, let web { UIApplication.shared.open(web) }
            }
        } else if let web {
            UIApplication.shared.open(web)
        }
    }
}

struct LinkedAppsView: View {
    @EnvironmentObject var store: Store
    @State private var adding = false

    var body: some View {
        Query(cmd: "list", args: ["kind": "link"]) { ls in
            List {
                ForEach(ls.array.sorted { $0.name.string < $1.name.string }) { l in
                    Button { LinkedApps.open(l) } label: {
                        HStack {
                            Image(systemName: l.kind.string == "investment" ? "chart.line.uptrend.xyaxis" : "building.columns")
                                .frame(width: 28)
                            Text(l.name.string)
                            Spacer()
                            Image(systemName: "arrow.up.forward").foregroundStyle(.secondary)
                        }
                    }
                    .tint(.primary)
                    .swipeActions { Button("Delete", role: .destructive) { store.call("delete", ["kind": "link", "id": l.id]) } }
                }
            }
        }
        .navigationTitle("Bank apps")
        .toolbar { Button { adding = true } label: { Image(systemName: "plus") }.accessibilityLabel(Text("Add link")) }
        .sheet(isPresented: $adding) { LinkEditor() }
    }
}

struct LinkEditor: View {
    @EnvironmentObject var store: Store
    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var web = "https://"
    @State private var ios = ""

    var body: some View {
        NavigationStack {
            Form {
                TextField("Name", text: $name)
                TextField("Website", text: $web).keyboardType(.URL).textInputAutocapitalization(.never)
                TextField("App link (optional, like chase://)", text: $ios).textInputAutocapitalization(.never)
            }
            .navigationTitle("New link")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Add") {
                        store.call("put", ["kind": "link", "value": ["name": name, "web": web, "ios": ios, "kind": "bank"]])
                        dismiss()
                    }
                    .disabled(name.isEmpty || !web.hasPrefix("https://"))
                }
            }
        }
    }
}
