import CoreImage
import SwiftUI
import UIKit
import UniformTypeIdentifiers

struct MoreView: View {
    @EnvironmentObject var store: Store

    var body: some View {
        List {
            SwiftUI.Section {
                ForEach([AppSection.insights, .spending, .goals, .transfers, .economy, .moving, .investments, .portfolio, .forecast, .apps].filter { s in
                    let f = s == .moving ? "moving" : s == .portfolio ? "portfolio" : s == .transfers ? "transfers" : ""
                    return f.isEmpty || store.settings["features"][f].isNil || store.settings["features"][f].bool
                }) { s in
                    NavigationLink { s.view } label: { TileLabel(s.title, symbol: s.icon, color: s.color) }
                }
            }
            SwiftUI.Section("Settings") {
                NavigationLink { ProfileSettings() } label: { TileLabel("Your profile", symbol: "person.fill", color: .blue) }
                NavigationLink { AppearanceSettings() } label: { TileLabel("Appearance", symbol: "paintbrush.fill", color: .pink) }
                NavigationLink { FeatureSettings() } label: { TileLabel("Features", symbol: "switch.2", color: .green) }
                NavigationLink { SecuritySettings() } label: { TileLabel("Security and privacy", symbol: "lock.shield.fill", color: .red) }
                NavigationLink { ConnectionSettings() } label: { TileLabel("Banks and prices", symbol: "building.columns.fill", color: .teal) }
                NavigationLink { SyncSettings() } label: { TileLabel("Sync devices", symbol: "laptopcomputer.and.iphone", color: .indigo) }
                NavigationLink { BackupSettings() } label: { TileLabel("Backups", symbol: "externaldrive.fill.badge.timemachine", color: .orange) }
                NavigationLink { DataSettings() } label: { TileLabel("Import, export and data", symbol: "tray.and.arrow.up.fill", color: .purple) }
                NavigationLink { UpdateSettings() } label: { TileLabel("Updates", symbol: "arrow.down.circle.fill", color: .graphite) }
                NavigationLink { AboutView() } label: { TileLabel("About and diagnostics", symbol: "info.circle.fill", color: .gray) }
            }
        }
        .navigationTitle("More")
    }
}

// MARK: security

struct SecuritySettings: View {
    @EnvironmentObject var store: Store
    @State private var bio = false
    @State private var decoyPass = ""
    @State private var decoySource = "real"
    @State private var oldPass = ""
    @State private var newPass = ""
    @State private var message: String?
    @State private var confirmErase = false

    var body: some View {
        Form {
            SwiftUI.Section {
                Picker("Auto-lock", selection: Binding(get: { store.autoLockMinutes }, set: { store.setSetting("auto_lock_min", $0) })) {
                    ForEach([1, 2, 5, 15, 30], id: \.self) { Text("\($0) min").tag($0) }
                    Text("Never").tag(0)
                }
                Toggle("Face ID / Touch ID", isOn: Binding(get: { bio }, set: { on in
                    Task {
                        do {
                            if on { try await store.enableBiometrics() } else { store.disableBiometrics() }
                        } catch { message = describe(error) }
                        bio = store.biometricsEnabled
                    }
                }))
                Toggle("Privacy screen", isOn: Binding(get: { store.privacyScreen }, set: { store.setSetting("privacy_screen", $0) }))
                Toggle("Hide amounts", isOn: $store.hideAmounts)
            } footer: {
                Text("The privacy screen hides balances in the app switcher and during screen recording. The vault locks after a minute in the background, or sooner if auto-lock is shorter.")
            }

            SwiftUI.Section {
                if store.call("decoy_status").enabled.bool {
                    Label("Decoy passphrase is set", systemImage: "theatermasks")
                    Button("Remove decoy", role: .destructive) { store.call("clear_decoy"); message = "Decoy removed" }
                } else {
                    SecureField("Decoy passphrase", text: $decoyPass)
                    Picker("Decoy data", selection: $decoySource) {
                        Text("From my data").tag("real")
                        Text("Made up").tag("generated")
                    }
                    if decoySource == "real" {
                        NavigationLink { DecoyVendorsView() } label: { Text("Hide vendors from the decoy") }
                    }
                    Button("Set decoy passphrase") {
                        let exclude = store.call("decoy_vendors").excluded.array.map(\.string)
                        let r = store.call("set_decoy", ["pass": decoyPass, "source": decoySource, "exclude": exclude])
                        message = r.error ?? "Decoy set. Unlocking with it shows a believable budget based on yours, with smaller amounts."
                        decoyPass = ""
                    }
                    .disabled(decoyPass.count < 4)
                }
            } header: {
                Text("Decoy mode")
            } footer: {
                Text("A second passphrase that opens a believable fake budget. Both live in the same encrypted file and look the same from outside, so nobody can tell a decoy exists.")
            }

            SwiftUI.Section {
                Picker("Erase after failed tries", selection: Binding(get: { Int(store.guardInfo.wipe_after.int) }, set: { _ = store.call("set_wipe_after", ["n": $0]) })) {
                    Text("Off").tag(0)
                    ForEach([5, 10, 20], id: \.self) { Text("\($0) tries").tag($0) }
                }
            } footer: {
                Text("After 5 wrong tries the app waits longer between each one. Erasing is permanent; keep a backup.")
            }

            SwiftUI.Section("Change passphrase") {
                SecureField("Current passphrase", text: $oldPass)
                SecureField("New passphrase", text: $newPass).textContentType(.newPassword)
                Button("Change") {
                    let r = store.call("change_passphrase", ["old": oldPass, "new": newPass])
                    message = r.error ?? "Passphrase changed"
                    oldPass = ""
                    newPass = ""
                    if r.error == nil, store.biometricsEnabled { Task { try? await store.enableBiometrics() } }
                }
                .disabled(oldPass.isEmpty || newPass.count < 8)
            }

            SwiftUI.Section {
                Button("Erase everything on this device", role: .destructive) { confirmErase = true }
            }
        }
        .navigationTitle("Security")
        .onAppear { bio = store.biometricsEnabled }
        .alert(message ?? "", isPresented: Binding(get: { message != nil }, set: { if !$0 { message = nil } })) { Button("OK") {} }
        .confirmationDialog("Erase all data on this device? This can't be undone.", isPresented: $confirmErase, titleVisibility: .visible) {
            Button("Erase", role: .destructive) { store.erase() }
        }
    }
}

// MARK: banks and prices

struct ConnectionSettings: View {
    @EnvironmentObject var store: Store
    @Environment(\.openURL) private var openURL
    @State private var token = ""
    @State private var stId = ""
    @State private var stKey = ""
    @State private var busy = false
    @State private var error: String?

    var body: some View {
        Form {
            SwiftUI.Section {
                if store.settings.simplefin_connected.bool {
                    Label("Connected", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
                    let at = store.settings.bank_synced_at.double
                    if at > 0 { LabeledContent("Last sync", value: Date(timeIntervalSince1970: at / 1000).formatted(.relative(presentation: .named))) }
                    ForEach(store.settings.bank_errors.array.map(\.string), id: \.self) { e in
                        Label(e, systemImage: "exclamationmark.triangle").foregroundStyle(.orange).font(.footnote)
                    }
                    Button("Sync now") { Task { busy = true; do { try await Automation.syncBanks(store) } catch { self.error = describe(error) }; busy = false } }
                        .disabled(busy)
                    Button("Disconnect", role: .destructive) { store.call("simplefin_disconnect"); store.settings = store.call("settings") }
                } else {
                    Link("Get a SimpleFIN setup token", destination: URL(string: "https://beta-bridge.simplefin.org/")!)
                    TextField("Paste setup token", text: $token, axis: .vertical).font(.callout.monospaced())
                    Button("Connect") {
                        Task {
                            busy = true
                            do { try await Automation.connectSimplefin(store, setupToken: token); token = "" } catch { self.error = describe(error) }
                            busy = false
                        }
                    }
                    .disabled(token.isEmpty || busy)
                }
                if let error { Text(error).foregroundStyle(.red).font(.footnote) }
            } header: {
                Text("Automatic bank sync")
            } footer: {
                Text("Banks sync every 4 hours while the app is open, and in the background while it's unlocked. SimpleFIN is read-only and your access key stays inside the encrypted vault.")
            }
            SwiftUI.Section {
                if store.settings.snaptrade_connected.bool {
                    Label("Connected", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
                    let at = store.settings.brokers_synced_at.double
                    if at > 0 { LabeledContent("Last sync", value: Date(timeIntervalSince1970: at / 1000).formatted(.relative(presentation: .named))) }
                    ForEach(store.settings.brokers_broken.array, id: \.id) { b in
                        Button("Reconnect \(b.name.string)", systemImage: "exclamationmark.triangle") {
                            Task { do { if let u = try await Automation.snaptradePortal(store, reconnect: b.id) { openURL(u) } } catch { self.error = describe(error) } }
                        }
                    }
                    ForEach(store.settings.brokers_errors.array.map(\.string), id: \.self) { e in
                        Label(e, systemImage: "exclamationmark.triangle").foregroundStyle(.orange).font(.footnote)
                    }
                    Button("Sync now") { Task { busy = true; do { try await Automation.syncBrokers(store) } catch { self.error = describe(error) }; busy = false } }
                        .disabled(busy)
                    Button("Add a brokerage") {
                        Task { do { if let u = try await Automation.snaptradePortal(store) { openURL(u) } } catch { self.error = describe(error) } }
                    }
                    Button("Disconnect", role: .destructive) { store.call("snaptrade_disconnect"); store.settings = store.call("settings") }
                } else {
                    Link("Make a free SnapTrade Personal key", destination: URL(string: "https://dashboard.snaptrade.com/")!)
                    TextField("Client ID", text: $stId).textInputAutocapitalization(.never).autocorrectionDisabled()
                    SecureField("Consumer key", text: $stKey)
                    Button("Connect") {
                        Task {
                            busy = true
                            do { try await Automation.connectSnaptrade(store, clientId: stId, consumerKey: stKey); stId = ""; stKey = "" } catch { self.error = describe(error) }
                            busy = false
                        }
                    }
                    .disabled(stId.isEmpty || stKey.isEmpty || busy)
                }
            } header: {
                Text("Brokerages: Robinhood, Fidelity and more")
            } footer: {
                Text("Read-only: balances and positions sync every 6 hours and count toward net worth. The key stays inside the encrypted vault, and the app can't place trades.")
            }
            SwiftUI.Section {
                Toggle("Update prices automatically", isOn: Binding(get: { store.settings.auto_prices.isNil || store.settings.auto_prices.bool }, set: { store.setSetting("auto_prices", $0) }))
                Toggle("Budget alerts", isOn: Binding(get: { store.settings.budget_alerts.isNil || store.settings.budget_alerts.bool }, set: { store.setSetting("budget_alerts", $0) }))
            } footer: {
                Text("Only ticker symbols go to Stooq and CoinGecko, never amounts.")
            }
        }
        .navigationTitle("Banks and prices")
    }
}

// MARK: sync

struct SyncSettings: View {
    @EnvironmentObject var store: Store
    @State private var server = "https://"
    @State private var invite = ""
    @State private var code = ""
    @State private var message: String?
    @State private var devices: [J] = []
    @State private var showCode = false

    var body: some View {
        Form {
            if store.settings.sync_server.string.isEmpty {
                SwiftUI.Section {
                    TextField("Server address", text: $server).keyboardType(.URL).textInputAutocapitalization(.never)
                    TextField("Invite code (if the server needs one)", text: $invite).textInputAutocapitalization(.never)
                    Button("Start syncing from this device") { Task { await setup(code: nil) } }.disabled(!server.hasPrefix("https://"))
                } header: { Text("New household") } footer: {
                    Text("Run your own server with Docker (see the README). Everything is encrypted on this device before it's sent, so the server can't read it.")
                }
                SwiftUI.Section("Join from another device") {
                    TextField("Link code", text: $code, axis: .vertical).font(.caption.monospaced()).textInputAutocapitalization(.never)
                    TextField("Invite code (if needed)", text: $invite).textInputAutocapitalization(.never)
                    Button("Join") { Task { await setup(code: code) } }.disabled(!code.hasPrefix("fluidbudgeting:sync"))
                }
            } else {
                SwiftUI.Section {
                    LabeledContent("Server", value: store.settings.sync_server.string)
                    let at = store.settings.devices_synced_at.double
                    if at > 0 { LabeledContent("Last sync", value: Date(timeIntervalSince1970: at / 1000).formatted(.relative(presentation: .named))) }
                    Button("Sync now") { Task { do { try await Automation.syncDevices(store); message = "Synced" } catch { message = describe(error) } } }
                    Button("Show link code for another device") { showCode = true }
                } footer: {
                    Text("The link code contains your encryption key. Only show it to your own devices.")
                }
                SwiftUI.Section("Devices") {
                    ForEach(devices) { d in
                        HStack {
                            Text(d.name.string)
                            Spacer()
                            Text(Date(timeIntervalSince1970: d.last_seen.double / 1000).formatted(.relative(presentation: .named))).font(.caption).foregroundStyle(.secondary)
                        }
                        .swipeActions { Button("Remove", role: .destructive) { Task { await revoke(d.id) } } }
                    }
                }
            }
            if let message { Text(message).font(.footnote) }
        }
        .navigationTitle("Sync devices")
        .task { await loadDevices() }
        .sheet(isPresented: $showCode) { LinkCodeSheet(code: store.call("sync_link_code").code.string) }
    }

    private func setup(code: String?) async {
        let r = code.map { store.call("sync_setup", ["code": $0.trimmingCharacters(in: .whitespacesAndNewlines)]) } ?? store.call("sync_setup", ["server": server])
        if let e = r.error { message = e; return }
        store.settings = store.call("settings")
        do {
            try await Automation.registerDevice(store, server: store.settings.sync_server.string, name: UIDevice.current.name, invite: invite)
            try await Automation.syncDevices(store)
            message = "Syncing"
            await loadDevices()
        } catch { message = describe(error) }
    }

    private func loadDevices() async {
        let base = store.settings.sync_server.string
        guard !base.isEmpty, let r = try? await Automation.http(base + "/v1/devices", headers: ["Authorization": "Bearer \(store.settings.sync_token.string)"]), r.status == 200 else { return }
        devices = J(string: r.body).array
    }

    private func revoke(_ id: String) async {
        _ = try? await Automation.http(store.settings.sync_server.string + "/v1/devices/\(id)", method: "DELETE", headers: ["Authorization": "Bearer \(store.settings.sync_token.string)"])
        await loadDevices()
    }
}

struct LinkCodeSheet: View {
    let code: String
    @Environment(\.dismiss) private var dismiss
    var body: some View {
        NavigationStack {
            VStack(spacing: 18) {
                if let img = qr(code) {
                    Image(uiImage: img).interpolation(.none).resizable().scaledToFit().frame(maxWidth: 260)
                }
                Text(code).font(.caption.monospaced()).textSelection(.enabled).padding()
                Button("Copy") { UIPasteboard.general.setItems([[UTType.plainText.identifier: code]], options: [.expirationDate: Date().addingTimeInterval(120), .localOnly: true]) }
                Text("Copied codes clear from the clipboard after 2 minutes and don't go to other devices.").font(.caption).foregroundStyle(.secondary)
            }
            .padding()
            .toolbar { Button("Done") { dismiss() } }
        }
    }

    private func qr(_ s: String) -> UIImage? {
        guard let f = CIFilter(name: "CIQRCodeGenerator") else { return nil }
        f.setValue(Data(s.utf8), forKey: "inputMessage")
        f.setValue("M", forKey: "inputCorrectionLevel")
        guard let out = f.outputImage, let cg = CIContext().createCGImage(out, from: out.extent) else { return nil }
        return UIImage(cgImage: cg)
    }
}

// MARK: backups

struct BackupSettings: View {
    @EnvironmentObject var store: Store
    @State private var adding = false
    @State private var message: String?

    var targets: [J] { store.settings.backup_targets.array }

    var body: some View {
        Form {
            SwiftUI.Section {
                ForEach(targets) { t in
                    VStack(alignment: .leading) {
                        Text(t.name.string)
                        Text(t.last_ok.int > 0 ? "Last backup \(Date(timeIntervalSince1970: t.last_ok.double / 1000).formatted(.relative(presentation: .named)))" : "Not run yet")
                            .font(.caption).foregroundStyle(.secondary)
                        if !t.last_error.string.isEmpty { Text(t.last_error.string).font(.caption).foregroundStyle(.red) }
                    }
                    .swipeActions {
                        Button("Delete", role: .destructive) { save(targets.filter { $0.id != t.id }.compactMap { $0.raw as? [String: Any] }) }
                    }
                }
                Button("Add destination") { adding = true }
                Button("Back up now") {
                    Task {
                        var all = targets.compactMap { $0.raw as? [String: Any] }
                        for i in all.indices { all[i]["last_ok"] = 0; all[i]["failures"] = 0 }
                        save(all)
                        await Backups.runDue(store)
                        message = "Done"
                    }
                }
                .disabled(targets.isEmpty)
            } footer: {
                Text("Backups are compressed and encrypted with your backup passphrase (XChaCha20-Poly1305, Argon2id). Missed runs catch up the next time the app is open and unlocked. Older backups still restore.")
            }
            SwiftUI.Section {
                Toggle("Encrypt backups", isOn: Binding(get: { !store.settings.backup_unencrypted.bool }, set: { store.setSetting("backup_unencrypted", !$0) }))
                SecureField("Backup passphrase", text: Binding(get: { store.settings.backup_pass.string }, set: { store.setSetting("backup_pass", $0) }))
                StrengthLabel(pass: store.settings.backup_pass.string)
            } footer: {
                if store.settings.backup_unencrypted.bool {
                    Text("Backups aren't encrypted. Anyone who gets a backup file can read your budget.").foregroundStyle(.red)
                } else if store.settings.backup_pass.string.isEmpty {
                    Text("Set a backup passphrase so backups can run. You'll need it to restore.")
                }
            }
            if let message { Text(message) }
        }
        .navigationTitle("Backups")
        .sheet(isPresented: $adding) { BackupTargetEditor { t in save(targets.compactMap { $0.raw as? [String: Any] } + [t]) } }
    }

    private func save(_ all: [[String: Any]]) { store.setSetting("backup_targets", all) }
}

struct BackupTargetEditor: View {
    @Environment(\.dismiss) private var dismiss
    let onSave: ([String: Any]) -> Void
    @State private var type = "folder"
    @State private var name = ""
    @State private var url = "https://"
    @State private var bucket = ""
    @State private var region = "us-east-1"
    @State private var accessKey = ""
    @State private var secret = ""
    @State private var username = ""
    @State private var password = ""
    @State private var remote = "sftp"
    @State private var path = ""
    @State private var bookmark = ""
    @State private var every = "days"
    @State private var keep = 14
    @State private var picking = false
    @State private var status: String?

    private var target: [String: Any] {
        [
            "id": UUID().uuidString.lowercased(), "name": name.isEmpty ? type.capitalized : name, "type": type, "url": url, "bucket": bucket,
            "region": region, "access_key": accessKey, "secret": secret, "username": username, "password": password,
            "remote": remote, "path": path, "bookmark": bookmark, "enabled": true,
            "schedule": ["every": every, "n": 1, "hour": 3, "minute": 0], "retention": ["keep_last": keep, "daily": 7, "weekly": 4, "monthly": 12],
        ]
    }

    var body: some View {
        NavigationStack {
            Form {
                Picker("Type", selection: $type) {
                    Text("Files / iCloud Drive").tag("folder")
                    Text("S3 compatible").tag("s3")
                    Text("WebDAV / Nextcloud").tag("webdav")
                    Text("HTTP(S) upload").tag("http")
                    Text("Via my server (SFTP, FTP, SMB, Drive, OneDrive, Dropbox)").tag("server")
                }
                TextField("Name", text: $name)
                switch type {
                case "folder":
                    Button(bookmark.isEmpty ? "Choose folder" : "Folder chosen") { picking = true }
                case "s3":
                    TextField("Endpoint", text: $url).keyboardType(.URL).textInputAutocapitalization(.never)
                    TextField("Bucket", text: $bucket).textInputAutocapitalization(.never)
                    TextField("Region", text: $region).textInputAutocapitalization(.never)
                    TextField("Access key", text: $accessKey).textInputAutocapitalization(.never)
                    SecureField("Secret key", text: $secret)
                case "server":
                    Picker("Remote", selection: $remote) { ForEach(["sftp", "ftp", "smb", "gdrive", "onedrive", "dropbox"], id: \.self) { Text($0) } }
                default:
                    TextField("URL", text: $url).keyboardType(.URL).textInputAutocapitalization(.never)
                    TextField("Username", text: $username).textInputAutocapitalization(.never)
                    SecureField("Password", text: $password)
                }
                if type != "folder" { TextField("Folder inside (optional)", text: $path).textInputAutocapitalization(.never) }
                Picker("How often", selection: $every) {
                    Text("Every hour").tag("hours")
                    Text("Every day").tag("days")
                    Text("Every week").tag("weeks")
                    Text("Every month").tag("months")
                }
                Stepper("Keep the last \(keep)", value: $keep, in: 1...365)
                Button("Test connection") {
                    Task {
                        do { try await Backups.test(J(target)); status = "Works" } catch { status = describe(error) }
                    }
                }
                if let status { Text(status).font(.footnote) }
            }
            .navigationTitle("Backup destination")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) { Button("Add") { onSave(target); dismiss() } }
            }
            .fileImporter(isPresented: $picking, allowedContentTypes: [.folder]) { r in
                if case let .success(u) = r {
                    do { bookmark = try Backups.bookmark(for: u); if name.isEmpty { name = u.lastPathComponent } } catch { status = describe(error) }
                }
            }
        }
    }
}

// MARK: data

struct ExportFile: Transferable {
    let data: Data
    let name: String
    static var transferRepresentation: some TransferRepresentation {
        DataRepresentation(exportedContentType: .data) { $0.data }.suggestedFileName { $0.name }
    }
}

struct DataSettings: View {
    @EnvironmentObject var store: Store
    @State private var restoring = false
    @State private var restorePass = ""
    @State private var message: String?
    @State private var showImport = false
    @State private var json: ExportFile?
    @State private var csv: ExportFile?
    @State private var backup: ExportFile?

    var body: some View {
        Form {
            SwiftUI.Section {
                if let json {
                    ShareLink(item: json, preview: SharePreview("FluidBudgeting export (JSON)")) { Label("Export JSON", systemImage: "curlybraces") }
                }
                if let csv {
                    ShareLink(item: csv, preview: SharePreview("Transactions (CSV)")) { Label("Export CSV", systemImage: "tablecells") }
                }
                if let backup {
                    ShareLink(item: backup, preview: SharePreview("FluidBudgeting backup")) { Label("Save a backup file", systemImage: "externaldrive") }
                } else {
                    ProgressView()
                }
            } header: {
                Text("Export")
            } footer: {
                Text("JSON and CSV exports are not encrypted. Backups use your backup passphrase if you set one.")
            }
            SwiftUI.Section("Import") {
                Button("Import transactions (CSV, OFX, QFX, QIF)") { showImport = true }
                SecureField("Backup passphrase (if encrypted)", text: $restorePass)
                Button("Restore from backup", role: .destructive) { restoring = true }
            }
            if let message { Text(message) }
        }
        .navigationTitle("Data")
        .task {
            json = ExportFile(data: Data(jsonString(store.call("export_json").raw ?? [String: Any]()).utf8), name: "fluidbudgeting-export.json")
            csv = ExportFile(data: Data(store.call("export_csv").csv.string.utf8), name: "fluidbudgeting-transactions.csv")
            if let b = try? Backups.archive(store) { backup = ExportFile(data: b, name: Backups.fileName()) }
        }
        .sheet(isPresented: $showImport) { ImportSheet() }
        .fileImporter(isPresented: $restoring, allowedContentTypes: [.data]) { r in
            guard case let .success(u) = r, u.startAccessingSecurityScopedResource() else { return }
            defer { u.stopAccessingSecurityScopedResource() }
            guard let d = try? Data(contentsOf: u) else { message = "Couldn't read that file"; return }
            let res = store.call("backup_restore", ["data": d.base64EncodedString(), "passphrase": restorePass.isEmpty ? NSNull() : restorePass])
            message = res.error ?? "Restored"
            restorePass = ""
        }
    }
}

// MARK: updates

struct UpdateSettings: View {
    @EnvironmentObject var store: Store
    @ObservedObject private var state = Updates.state
    @State private var checking = false
    @State private var message: String?
    @State private var interval = Updates.interval
    @State private var channel = Updates.channel

    var body: some View {
        Form {
            SwiftUI.Section {
                LabeledContent("Version", value: Updates.current)
                LabeledContent("Installed from", value: Updates.sourceLabel)
                if let r = state.available {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Version \(r.version) is available").bold()
                        Text(r.notes).font(.caption).lineLimit(8)
                    }
                    Button("Update") { Updates.open(r) }
                }
                Button(checking ? "Checking..." : "Check now") {
                    Task {
                        checking = true
                        do { message = try await Updates.check() == nil ? "You're up to date" : nil } catch { message = describe(error) }
                        checking = false
                    }
                }
                .disabled(checking)
                if let message { Text(message).font(.footnote) }
            }
            SwiftUI.Section {
                Picker("Check", selection: $interval) {
                    Text("Daily").tag("daily")
                    Text("Weekly").tag("weekly")
                    Text("Only when I ask").tag("manual")
                }
                Picker("Channel", selection: $channel) {
                    Text("Stable").tag("stable")
                    Text("Beta").tag("beta")
                }
            } footer: {
                Text("AltStore and SideStore update the app from the FluidBudgeting source. Xcode builds: download the new Xcode project zip and build again. TestFlight and App Store: coming soon.")
            }
        }
        .navigationTitle("Updates")
        .onChange(of: interval) { _, v in var p = Updates.prefs; p["interval"] = v; Updates.prefs = p }
        .onChange(of: channel) { _, v in var p = Updates.prefs; p["channel"] = v; Updates.prefs = p }
    }
}

// MARK: about

struct AboutView: View {
    @EnvironmentObject var store: Store
    @State private var copied = false

    var body: some View {
        Form {
            SwiftUI.Section {
                LabeledContent("App", value: Updates.current)
                LabeledContent("Core", value: coreVersion())
                LabeledContent("License", value: "Apache-2.0")
                Link("Source code", destination: URL(string: "https://github.com/\(ReleaseInfo.repo)")!)
            }
            SwiftUI.Section {
                Text(ReleaseInfo.keyFingerprint).font(.caption.monospaced()).textSelection(.enabled)
                Link("How to verify downloads", destination: URL(string: ReleaseInfo.verifyDocs)!)
            } header: { Text("Release signing key") } footer: {
                Text("Official releases are signed with this OpenPGP key. It's also on keys.openpgp.org and in docs/release-key.asc.")
            }
            SwiftUI.Section {
                Button(copied ? "Copied" : "Copy diagnostics") {
                    // Counts and versions only: no names, amounts, keys or tokens.
                    var d = store.call("diagnostics").dict.mapValues { $0.raw ?? NSNull() }
                    d["platform"] = "iOS \(UIDevice.current.systemVersion)"
                    d["device"] = UIDevice.current.model
                    d["install"] = Updates.sourceLabel
                    UIPasteboard.general.string = jsonString(d)
                    copied = true
                }
            } footer: {
                Text("No telemetry. Diagnostics contain counts and versions only and are copied for you to paste into an issue.")
            }
        }
        .navigationTitle("About")
    }
}
