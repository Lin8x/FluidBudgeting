import Foundation
import UIKit

/// In-app update checks for the iOS build. Sideloaded installs (AltStore, SideStore, or a
/// self-signed Xcode build) can't replace themselves, so the app checks GitHub releases daily
/// (with per-install jitter), notifies, and hands off to the right place.
@MainActor
enum Updates {
    static let repo = "Lin8x/FluidBudgeting"
    static var current: String { Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? coreVersion() }

    enum Source: String { case sideloaded, xcode, testflight }

    /// How this copy was installed. AltStore and SideStore add ALTDeviceID to Info.plist;
    /// TestFlight builds carry a sandbox receipt.
    static var source: Source {
        if Bundle.main.appStoreReceiptURL?.lastPathComponent == "sandboxReceipt" { return .testflight }
        if let s = Bundle.main.object(forInfoDictionaryKey: "ALTDeviceID") as? String, !s.isEmpty { return .sideloaded }
        return .xcode
    }

    static var sourceLabel: String {
        switch source {
        case .sideloaded: "AltStore / SideStore"
        case .testflight: "TestFlight"
        case .xcode: "Xcode build"
        }
    }

    struct Release {
        let version: String
        let notes: String
        let url: URL
    }

    static let state = UpdateState()
    static var available: Release? {
        get { state.available }
        set { state.available = newValue }
    }

    static var prefs: [String: Any] {
        get { UserDefaults.standard.dictionary(forKey: "updates") ?? [:] }
        set { UserDefaults.standard.set(newValue, forKey: "updates") }
    }
    static var interval: String { prefs["interval"] as? String ?? "daily" }
    static var channel: String { prefs["channel"] as? String ?? "stable" }

    static func maybeCheck(_ s: Store) async {
        let last = UInt64(prefs["last_check_ms"] as? Double ?? 0)
        guard let node = Keychain.get("node").flatMap(UInt64.init),
              updateDue(interval: interval, lastCheckMs: last, installId: node, nowMs: Fmt.nowMs()) else { return }
        if let r = try? await check(), version_newer(r.version) {
            await Automation.notify("FluidBudgeting \(r.version) is available", "Open Settings > Updates to install it.")
        }
    }

    private static func version_newer(_ v: String) -> Bool { versionNewer(candidate: v, current: current) }

    /// Latest stable (or pre-release on the beta channel) from GitHub.
    @discardableResult
    static func check() async throws -> Release? {
        var p = prefs
        p["last_check_ms"] = Double(Fmt.nowMs())
        prefs = p
        let url = channel == "beta" ? "https://api.github.com/repos/\(repo)/releases?per_page=10" : "https://api.github.com/repos/\(repo)/releases/latest"
        let r = try await Automation.http(url, headers: ["Accept": "application/vnd.github+json"])
        guard r.status == 200 else { throw AppError("Update check failed (\(r.status))") }
        let j = J(string: r.body)
        let rel = channel == "beta" ? (j.array.first { !$0.draft.bool } ?? J(nil)) : j
        guard !rel.isNil else { return nil }
        let v = rel.tag_name.string.trimmingCharacters(in: CharacterSet(charactersIn: "v"))
        let out = Release(version: v, notes: rel.body.string, url: URL(string: rel.html_url.string) ?? URL(string: "https://github.com/\(repo)/releases")!)
        available = version_newer(v) ? out : nil
        return available
    }

    /// Where "Update" sends the user for this install method.
    static func open(_ r: Release) {
        let source = "https://lin8x.github.io/FluidBudgeting/altstore.json"
        let tries: [URL]
        switch self.source {
        case .sideloaded: tries = [URL(string: "altstore://source?url=\(source)")!, URL(string: "sidestore://source?url=\(source)")!, r.url]
        case .testflight: tries = [URL(string: "itms-beta://")!, r.url]
        case .xcode: tries = [r.url]
        }
        openFirst(tries)
    }

    private static func openFirst(_ urls: [URL]) {
        guard let u = urls.first else { return }
        UIApplication.shared.open(u) { ok in
            if !ok { Task { @MainActor in openFirst(Array(urls.dropFirst())) } }
        }
    }
}

@MainActor
final class UpdateState: ObservableObject {
    @Published var available: Updates.Release?
}
