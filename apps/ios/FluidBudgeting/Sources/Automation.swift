import BackgroundTasks
import Foundation
import UserNotifications

/// Everything that runs on its own: bank sync (SimpleFIN), investment prices,
/// end-to-end encrypted device sync, net worth snapshots, budget alerts and update checks.
/// Mirrors web/src/lib/automation.ts so every platform behaves the same.
@MainActor
enum Automation {
    static let refreshId = "io.github.lin8x.fluidbudgeting.refresh"
    private static let hour: Double = 3_600_000
    private static var syncing: Task<Void, Error>?

    static let session: URLSession = {
        let c = URLSessionConfiguration.ephemeral
        c.timeoutIntervalForRequest = 20
        c.httpCookieStorage = nil
        c.urlCache = nil
        c.httpAdditionalHeaders = ["User-Agent": "FluidBudgeting-iOS"]
        return URLSession(configuration: c)
    }()

    struct Response {
        let status: Int
        let body: String
    }

    static func http(_ url: String, method: String = "GET", headers: [String: String] = [:], body: String? = nil) async throws -> Response {
        guard let u = URL(string: url), u.scheme == "https" || u.host == "localhost" || u.host == "127.0.0.1" else {
            throw AppError("Only HTTPS addresses are allowed")
        }
        var r = URLRequest(url: u)
        r.httpMethod = method
        headers.forEach { r.setValue($1, forHTTPHeaderField: $0) }
        if let body { r.httpBody = Data(body.utf8) }
        let (data, resp) = try await session.data(for: r)
        return Response(status: (resp as? HTTPURLResponse)?.statusCode ?? 0, body: String(decoding: data, as: UTF8.self))
    }

    // MARK: banks

    static func connectSimplefin(_ s: Store, setupToken: String) async throws {
        let claim = s.call("simplefin_claim_url", ["token": setupToken.trimmingCharacters(in: .whitespacesAndNewlines)])
        if let e = claim.error { throw AppError(e) }
        let r = try await http(claim.url.string, method: "POST", headers: ["Content-Length": "0"], body: "")
        guard r.status == 200 else {
            throw AppError(r.status == 403 ? "That setup token was already used. Make a new one at SimpleFIN Bridge." : "SimpleFIN error \(r.status)")
        }
        let c = s.call("simplefin_connect", ["access_url": r.body.trimmingCharacters(in: .whitespacesAndNewlines)])
        if let e = c.error { throw AppError(e) }
        s.settings = s.call("settings")
        try await syncBanks(s)
    }

    /// Keep a failed sync visible in Settings until one works.
    private static func recorded(_ s: Store, _ key: String, _ f: () async throws -> Void) async throws {
        s.setSetting("\(key)_tried_at", Fmt.nowMs())
        do { try await f() } catch {
            if s.unlocked { s.setSetting("\(key)_errors", [describe(error)]) }
            throw error
        }
    }

    static func syncBanks(_ s: Store) async throws {
        guard s.settings["simplefin_connected"].bool else { return }
        try await recorded(s, "bank") { try await fetchBanks(s) }
    }

    private static func fetchBanks(_ s: Store) async throws {
        let req = s.call("simplefin_request")
        if let e = req.error { throw AppError(e) }
        let r = try await http(req.url.string, headers: ["Authorization": req.auth.string])
        if r.status == 403 { throw AppError("SimpleFIN access was revoked. Connect again in Settings.") }
        if r.status == 402 { throw AppError("Your SimpleFIN subscription needs payment before banks can sync.") }
        guard r.status == 200 else { throw AppError("SimpleFIN error \(r.status)") }
        let res = s.call("simplefin_apply", ["body": r.body])
        if let e = res.error { throw AppError(e) }
        s.setSetting("bank_synced_at", Fmt.nowMs())
    }

    // MARK: brokerages (SnapTrade Personal key, read-only)

    private static func snap(_ s: Store, _ method: String, _ path: String, body: [String: Any]? = nil) async throws -> String {
        var args: [String: Any] = ["method": method, "path": path]
        if let body { args["body"] = body }
        let req = s.call("snaptrade_sign", args)
        if let e = req.error { throw AppError(e) }
        var headers: [String: String] = [:]
        if let h = req.headers.raw as? [String: Any] { for (k, v) in h { headers[k] = "\(v)" } }
        let r = try await http(req.url.string, method: method, headers: headers, body: req.body.isNil ? nil : req.body.string)
        if r.status == 401 || r.status == 403 { throw AppError("SnapTrade rejected the key. Check the client ID and consumer key.") }
        guard (200..<300).contains(r.status) else { throw AppError("SnapTrade error \(r.status)") }
        return r.body
    }

    static func connectSnaptrade(_ s: Store, clientId: String, consumerKey: String) async throws {
        let c = s.call("snaptrade_connect", ["client_id": clientId, "consumer_key": consumerKey])
        if let e = c.error { throw AppError(e) }
        do { try await syncBrokers(s) } catch {
            s.call("snaptrade_disconnect")
            throw error
        }
        s.settings = s.call("settings")
    }

    /// With a connection id, repairs that connection, which keeps its accounts.
    static func snaptradePortal(_ s: Store, reconnect: String? = nil) async throws -> URL? {
        let body = J(string: try await snap(s, "POST", "/api/v1/snapTrade/login", body: reconnect.map { ["reconnect": $0] }))
        return URL(string: body.redirectURI.string)
    }

    static func syncBrokers(_ s: Store) async throws {
        try await recorded(s, "brokers") { try await fetchBrokers(s) }
    }

    private static func fetchBrokers(_ s: Store) async throws {
        let accounts = try await snap(s, "GET", "/api/v1/accounts")
        let parsed = J(string: accounts)
        let list = parsed.array.isEmpty ? parsed.results.array : parsed.array
        var positions: [String: Any] = [:]
        var failed = "SnapTrade sent an unexpected response"
        for a in list where !a.id.isEmpty {
            do { positions[a.id] = try await snap(s, "GET", "/api/v1/accounts/\(a.id)/positions/all") } catch { failed = describe(error) }
        }
        let connections = (try? await snap(s, "GET", "/api/v1/authorizations")) ?? "[]"
        let res = s.call("snaptrade_apply", ["accounts": accounts, "positions": positions, "connections": connections])
        if let e = res.error { throw AppError(e) }
        let stale = res.stale.array.map(\.string)
        if !stale.isEmpty {
            s.setSetting("brokers_errors", ["Couldn't update \(stale.joined(separator: ", ")): \(failed)"])
        }
    }

    // MARK: prices

    @discardableResult
    static func refreshPrices(_ s: Store) async -> Int64 {
        var n: Int64 = 0
        for q in s.call("price_requests").array {
            if let r = try? await http(q.url.string), r.status == 200 {
                n += s.call("price_apply", ["provider": q.provider.string, "body": r.body]).updated.int
            }
        }
        s.setSetting("prices_at", Fmt.nowMs())
        return n
    }

    // MARK: devices

    private static func api(_ s: Store, _ path: String, method: String = "GET", body: Any? = nil) async throws -> J {
        let base = s.settings["sync_server"].string.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        let r = try await http(base + path, method: method,
                               headers: ["Content-Type": "application/json", "Authorization": "Bearer \(s.settings["sync_token"].string)"],
                               body: body.map(jsonString))
        if r.status == 401 { throw AppError("This device was removed from sync") }
        guard (200..<300).contains(r.status) else { throw AppError("Sync server error \(r.status)") }
        return J(string: r.body)
    }

    static func registerDevice(_ s: Store, server: String, name: String, invite: String) async throws {
        let base = server.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        let r = try await http(base + "/v1/devices", method: "POST", headers: ["Content-Type": "application/json"],
                               body: jsonString(["name": name, "invite": invite]))
        guard r.status == 200 else { throw AppError(r.body.isEmpty ? "Server error \(r.status)" : r.body) }
        s.setSetting("sync_token", J(string: r.body).token.string)
    }

    static func syncDevices(_ s: Store) async throws {
        if let running = syncing { return try await running.value }
        let t = Task { try await syncOnce(s) }
        syncing = t
        defer { syncing = nil }
        try await t.value
    }

    private static func syncOnce(_ s: Store) async throws {
        guard !s.settings["sync_server"].string.isEmpty, !s.settings["sync_token"].string.isEmpty else { return }
        let push = s.call("sync_push")
        if !push.batches.array.isEmpty {
            _ = try await api(s, "/v1/sync/push", method: "POST", body: ["batches": push.batches.raw ?? [Any]()])
            s.call("sync_ack", ["ops": push.ops.raw ?? [Any]()])
        }
        for _ in 0..<50 {
            let cursor = s.call("sync_cursor").cursor.int
            let pull = try await api(s, "/v1/sync/pull?after=\(cursor)")
            if pull.batches.array.isEmpty { break }
            s.call("sync_pull_apply", ["batches": pull.batches.raw ?? [Any](), "cursor": pull.cursor.int])
            s.revision += 1
            if !pull.more.bool { break }
        }
        s.setSetting("devices_synced_at", Fmt.nowMs())
    }

    // MARK: loop

    /// Time to sync again? After a failed try, wait an hour: SimpleFIN turns off a connection
    /// that asks more than about 24 times a day.
    private static func due(_ now: Double, _ syncedAt: Double, _ triedAt: Double, every: Double) -> Bool {
        now - syncedAt > every && now - triedAt > hour
    }

    static func run(_ s: Store, force: Bool) async {
        s.settings = s.call("settings")
        let st = s.settings
        let now = Double(Fmt.nowMs())
        if force || now - st.devices_synced_at.double > 5 * 60_000 {
            do { try await syncDevices(s) } catch { s.show(describe(error)) }
        }
        if st.simplefin_connected.bool, force || due(now, st.bank_synced_at.double, st.bank_tried_at.double, every: 4 * hour) {
            do { try await syncBanks(s) } catch { s.show(describe(error)) }
        }
        if st.snaptrade_connected.bool, force || due(now, st.brokers_synced_at.double, st.brokers_tried_at.double, every: 6 * hour) {
            do { try await syncBrokers(s) } catch { s.show(describe(error)) }
        }
        if st.auto_prices.isNil || st.auto_prices.bool, force || now - st.prices_at.double > hour {
            await refreshPrices(s)
        }
        s.call("snapshot")
        await budgetAlerts(s)
        await Backups.runDue(s)
        await Updates.maybeCheck(s)
        s.settings = s.call("settings")
    }

    private static func budgetAlerts(_ s: Store) async {
        if !s.settings.budget_alerts.isNil && !s.settings.budget_alerts.bool { return }
        let month = String(Fmt.today.prefix(7))
        let sent = s.settings.alerts_sent[month].array.map(\.string)
        let fresh = s.call("budgets").array.filter { $0.over.bool && !sent.contains($0.id) }
        for b in fresh {
            await notify("Over budget", "\(b.name.string) is over its budget this month.")
        }
        if !fresh.isEmpty {
            s.setSetting("alerts_sent", [month: sent + fresh.map(\.id)])
        }
    }

    static func notify(_ title: String, _ body: String) async {
        let c = UNUserNotificationCenter.current()
        guard (try? await c.requestAuthorization(options: [.alert, .sound])) == true else { return }
        let n = UNMutableNotificationContent()
        n.title = title
        n.body = body
        try? await c.add(UNNotificationRequest(identifier: UUID().uuidString, content: n, trigger: nil))
    }

    // MARK: background refresh

    nonisolated static func registerBackgroundTask() {
        BGTaskScheduler.shared.register(forTaskWithIdentifier: refreshId, using: nil) { task in
            Task { @MainActor in
                scheduleBackgroundRefresh()
                // The vault key is only in memory while unlocked; a locked app has nothing to sync.
                let store = BackgroundStore.current
                guard let store, store.unlocked else { task.setTaskCompleted(success: true); return }
                let work = Task { await store.runAuto() }
                task.expirationHandler = { work.cancel() }
                await work.value
                task.setTaskCompleted(success: true)
            }
        }
    }

    static func scheduleBackgroundRefresh() {
        let r = BGAppRefreshTaskRequest(identifier: refreshId)
        r.earliestBeginDate = Date(timeIntervalSinceNow: 15 * 60)
        try? BGTaskScheduler.shared.submit(r)
    }
}

/// Weak handle so the background task can reach the live store.
@MainActor
enum BackgroundStore {
    static weak var current: Store?
}
