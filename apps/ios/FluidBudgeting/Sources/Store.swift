import Foundation
import LocalAuthentication
import SwiftUI
import UIKit

/// Owns the Rust core, the encrypted vault file and the lock state.
/// Nothing readable is kept outside the vault: balances only exist in memory while unlocked.
@MainActor
final class Store: ObservableObject {
    @Published var unlocked = false
    @Published var shielded = false
    @Published var section: AppSection = .overview
    @Published var settings = J(nil)
    @Published var revision = 0
    @Published var toast: String?
    @Published var lastAuto: Date?
    @Published var onboarding = false
    /// "Hide amounts" eye toggle: balances show as dots until revealed.
    @Published var hideAmounts = UserDefaults.standard.bool(forKey: "hideAmounts") {
        didSet {
            UserDefaults.standard.set(hideAmounts, forKey: "hideAmounts")
            Fmt.hidden = hideAmounts
            revision += 1
        }
    }

    private var core: FluidCore?
    private var backgroundedAt: Date?
    private var autoTask: Task<Void, Never>?
    private var pushTask: Task<Void, Never>?

    static let writes: Set<String> = [
        "put", "patch", "delete", "move_vendor", "set_txn_category", "import", "resolve",
        "simplefin_apply", "snaptrade_apply", "price_apply", "backup_restore", "snapshot",
        "apply_standards", "dismiss_tip", "set_feature", "set_random",
    ]

    init() {
        boot()
        BackgroundStore.current = self
        NotificationCenter.default.addObserver(forName: UIScreen.capturedDidChangeNotification, object: nil, queue: .main) { [weak self] _ in
            Task { @MainActor in self?.shielded = UIScreen.main.isCaptured && (self?.unlocked ?? false) }
        }
    }

    // MARK: files

    private static var dir: URL {
        let d = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("FluidBudgeting", isDirectory: true)
        try? FileManager.default.createDirectory(at: d, withIntermediateDirectories: true,
                                                 attributes: [.protectionKey: FileProtectionType.complete])
        var u = d
        var rv = URLResourceValues()
        rv.isExcludedFromBackup = false // the vault is encrypted; iCloud device backups are fine
        try? u.setResourceValues(rv)
        return d
    }

    private static var vaultURL: URL { dir.appendingPathComponent("vault.fbv") }
    private static var guardURL: URL { dir.appendingPathComponent("guard.json") }

    private static func write(_ data: Data, to url: URL) {
        // Atomic and readable only while the device is unlocked.
        try? data.write(to: url, options: [.atomic, .completeFileProtection])
    }

    private static var nodeId: UInt64 {
        if let s = Keychain.get("node"), let n = UInt64(s) { return n }
        let n = UInt64.random(in: 1...(1 << 53 - 1))
        Keychain.set("node", String(n))
        return n
    }

    func boot() {
        let vault = try? Data(contentsOf: Self.vaultURL)
        let guardJson = (try? Data(contentsOf: Self.guardURL)).map { String(decoding: $0, as: UTF8.self) }
        core = try? FluidCore(vault: vault, guard: guardJson, node: Self.nodeId)
    }

    private func persist() {
        guard let core else { return }
        if let v = core.takeVault() {
            if v.isEmpty {
                try? FileManager.default.removeItem(at: Self.vaultURL)
            } else {
                Self.write(v, to: Self.vaultURL)
            }
        }
        Self.write(Data(core.guard().utf8), to: Self.guardURL)
    }

    // MARK: lock

    var status: J { J(string: core?.status(now: Fmt.nowMs()) ?? "{}") }
    var guardInfo: J { J(string: core?.guard() ?? "{}") }

    func create(pass: String, sample: Bool) throws {
        try core?.create(pass: pass, now: Fmt.nowMs(), sample: sample)
        persist()
        didUnlock()
        onboarding = !sample
    }

    func unlock(pass: String) throws {
        defer { persist() }
        try core?.unlock(pass: pass, now: Fmt.nowMs())
        didUnlock()
        offerBiometricsIfUseful()
    }

    /// Asked once after a passphrase unlock, when the device has Face ID or Touch ID.
    @Published var offerBiometrics = false

    func offerBiometricsIfUseful() {
        guard !biometricsEnabled, !onboarding, !UserDefaults.standard.bool(forKey: "bioAsked") else { return }
        var err: NSError?
        if LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &err) { offerBiometrics = true }
    }

    var biometryName: String {
        let ctx = LAContext()
        var err: NSError?
        _ = ctx.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &err)
        return ctx.biometryType == .touchID ? "Touch ID" : (ctx.biometryType == .opticID ? "Optic ID" : "Face ID")
    }

    func unlockWithBiometrics() async throws {
        let token = try await Keychain.readBiometric(reason: "Unlock FluidBudgeting")
        try core?.unlockWithToken(token: token, now: Fmt.nowMs())
        persist()
        didUnlock()
    }

    private func didUnlock() {
        settings = call("settings")
        Fmt.currency = settings["currency"].string.isEmpty ? "USD" : settings["currency"].string
        Fmt.hidden = hideAmounts
        unlocked = true
        shielded = UIScreen.main.isCaptured
        section = .overview
        startAuto()
    }

    func lock() {
        autoTask?.cancel()
        pushTask?.cancel()
        core?.lock()
        settings = J(nil)
        unlocked = false
        section = .overview
        revision += 1
    }

    func erase() {
        core?.erase()
        persist()
        Keychain.deleteBiometric()
        lock()
    }

    var autoLockMinutes: Int {
        let v = settings["auto_lock_min"]
        return v.isNil ? 5 : Int(v.int)
    }

    var privacyScreen: Bool { settings["privacy_screen"].isNil || settings["privacy_screen"].bool }

    func scenePhaseChanged(_ phase: ScenePhase) {
        switch phase {
        case .background:
            backgroundedAt = Date()
            shielded = unlocked && privacyScreen
            if unlocked {
                Automation.scheduleBackgroundRefresh()
            }
        case .inactive:
            shielded = unlocked && privacyScreen
        case .active:
            if unlocked, autoLockMinutes > 0, let t = backgroundedAt, Date().timeIntervalSince(t) > Double(min(autoLockMinutes * 60, 60)) {
                // In the background the vault locks after at most a minute.
                lock()
            }
            backgroundedAt = nil
            shielded = unlocked && UIScreen.main.isCaptured
            if unlocked { Task { await runAuto() } }
        @unknown default:
            break
        }
    }

    // MARK: commands

    /// Run one core command. Arguments are merged into `{"cmd": name}`.
    @discardableResult
    func call(_ cmd: String, _ args: [String: Any] = [:]) -> J {
        guard let core else { return J(["error": "Core failed to load"]) }
        var body = args
        body["cmd"] = cmd
        let out = J(string: core.call(cmd: jsonString(body), now: Fmt.nowMs()))
        if Self.writes.contains(cmd) || ["set_setting", "start_fresh", "try_sample", "set_decoy", "clear_decoy", "change_passphrase", "set_wipe_after", "sync_setup",
                                         "sync_ack", "sync_pull_apply", "simplefin_connect", "simplefin_disconnect", "snaptrade_connect", "snaptrade_disconnect"].contains(cmd) {
            persist()
        }
        if Self.writes.contains(cmd) {
            revision += 1
            schedulePush()
        }
        if cmd == "set_setting" || cmd == "set_feature" {
            if cmd == "set_setting" { revision += 1 }
            settings = call("settings")
            Fmt.currency = settings["currency"].string.isEmpty ? "USD" : settings["currency"].string
        }
        return out
    }

    /// Leave sample data for an empty budget of your own (About you and preferences stay),
    /// then walk through setup.
    func startFresh() {
        let r = call("start_fresh")
        guard r["error"].string.isEmpty else { return }
        settings = call("settings")
        revision += 1
        onboarding = true
    }

    func setSetting(_ key: String, _ value: Any) {
        call("set_setting", ["key": key, "value": value])
    }

    func show(_ message: String) {
        toast = message
        Task {
            try? await Task.sleep(for: .seconds(3))
            if toast == message { toast = nil }
        }
    }

    // MARK: automatic work

    private func startAuto() {
        autoTask?.cancel()
        autoTask = Task { [weak self] in
            while !Task.isCancelled {
                await self?.runAuto()
                try? await Task.sleep(for: .seconds(15 * 60))
            }
        }
    }

    func runAuto(force: Bool = false) async {
        guard unlocked else { return }
        await Automation.run(self, force: force)
        lastAuto = Date()
        revision += 1
    }

    private func schedulePush() {
        pushTask?.cancel()
        pushTask = Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(1500))
            guard let self, !Task.isCancelled, self.unlocked else { return }
            try? await Automation.syncDevices(self)
        }
    }

    // MARK: biometrics

    var biometricsEnabled: Bool { Keychain.hasBiometric }

    func enableBiometrics() async throws {
        let ctx = LAContext()
        var err: NSError?
        guard ctx.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &err) else {
            throw AppError("Face ID or Touch ID isn't available on this device")
        }
        let token = call("unlock_token")["token"].string
        guard !token.isEmpty else { throw AppError("Unlock with your passphrase first") }
        try Keychain.saveBiometric(token)
    }

    func disableBiometrics() { Keychain.deleteBiometric() }

    // MARK: deep links

    func handle(url: URL) {
        // fluidbudgeting://section/<name>, only navigation, never data.
        guard url.scheme == "fluidbudgeting", unlocked else { return }
        if let s = AppSection(rawValue: url.lastPathComponent) { section = s }
    }
}

struct AppError: LocalizedError {
    let message: String
    init(_ m: String) { message = m }
    var errorDescription: String? { message }
}

