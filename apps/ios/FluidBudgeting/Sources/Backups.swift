import CryptoKit
import Foundation

/// Scheduled backups from the iOS app. Destinations: a Files folder (iCloud Drive, On My iPhone,
/// or any file provider), S3 and S3-compatible storage, WebDAV (Nextcloud), HTTP(S) PUT/POST,
/// and your FluidBudgeting server (which hands SFTP, FTP, SMB, Google Drive, OneDrive and
/// Dropbox to rclone). Target settings are shared with every other app through sync.
@MainActor
enum Backups {
    static func fileName(_ d: Date = Date()) -> String {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime]
        f.timeZone = TimeZone(identifier: "UTC")
        let s = f.string(from: d).replacingOccurrences(of: ":", with: "-").prefix(19)
        return "fluidbudgeting-\(s)Z.fbbackup"
    }

    static func archive(_ s: Store) throws -> Data {
        let pass = s.settings.backup_pass.string
        let r = s.call("backup_create", ["passphrase": pass.isEmpty ? NSNull() : pass])
        if let e = r.error { throw AppError(e) }
        guard let d = Data(base64Encoded: r.data.string) else { throw AppError("Backup failed") }
        return d
    }

    static func runDue(_ s: Store) async {
        guard var targets = s.settings.backup_targets.raw as? [[String: Any]], !targets.isEmpty else { return }
        var changed = false
        var data: Data?
        let now = Fmt.nowMs()
        for i in targets.indices {
            let t = J(targets[i])
            guard t.enabled.bool else { continue }
            let due = backupDue(scheduleJson: jsonString(t.schedule.raw ?? ["every": "days"] as [String: Any]),
                                lastOkMs: UInt64(max(0, t.last_ok.int)), failures: UInt32(max(0, t.failures.int)),
                                lastTryMs: UInt64(max(0, t.last_try.int)), nowMs: now)
            guard due else { continue }
            targets[i]["last_try"] = now
            changed = true
            do {
                if data == nil { data = try archive(s) }
                try await upload(t, name: fileName(), data: data!)
                targets[i]["last_ok"] = Fmt.nowMs()
                targets[i]["failures"] = 0
                targets[i]["last_error"] = ""
                let names = (try? await list(t)) ?? []
                for n in backupPrune(names: names, retentionJson: jsonString(t.retention.raw ?? [String: Any]())) {
                    try? await remove(t, name: n)
                }
            } catch {
                let f = t.failures.int + 1
                targets[i]["failures"] = f
                targets[i]["last_error"] = describe(error)
                if f >= 3 { await Automation.notify("Backup failed", "\(t.name.string): \(describe(error))") }
            }
        }
        if changed { s.setSetting("backup_targets", targets) }
    }

    // MARK: destinations

    private static func key(_ t: J, _ name: String) -> String {
        let dir = t.path.string.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        return dir.isEmpty ? name : "\(dir)/\(name)"
    }

    private static func basic(_ t: J) -> [String: String] {
        guard !t.username.string.isEmpty else { return [:] }
        return ["Authorization": "Basic " + Data("\(t.username.string):\(t.password.string)".utf8).base64EncodedString()]
    }

    private static func send(_ url: String, method: String, headers: [String: String] = [:], body: Data? = nil) async throws -> (Int, Data) {
        guard let u = URL(string: url), u.scheme == "https" || u.host == "localhost" else { throw AppError("Only HTTPS addresses are allowed") }
        var r = URLRequest(url: u)
        r.httpMethod = method
        headers.forEach { r.setValue($1, forHTTPHeaderField: $0) }
        r.httpBody = body
        let (d, resp) = try await Automation.session.data(for: r)
        return ((resp as? HTTPURLResponse)?.statusCode ?? 0, d)
    }

    private static func server(_ path: String, method: String, body: Data? = nil) async throws -> (Int, Data) {
        guard let s = BackgroundStore.current else { throw AppError("Locked") }
        let base = s.settings.sync_server.string.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        guard !base.isEmpty else { throw AppError("Connect a FluidBudgeting server in Settings > Sync to use this destination.") }
        return try await send(base + path, method: method, headers: ["Authorization": "Bearer \(s.settings.sync_token.string)"], body: body)
    }

    private static func enc(_ s: String) -> String {
        s.addingPercentEncoding(withAllowedCharacters: .alphanumerics.union(CharacterSet(charactersIn: "-._~"))) ?? s
    }

    static func upload(_ t: J, name: String, data: Data) async throws {
        let k = key(t, name)
        let status: Int
        switch t.type.string {
        case "folder":
            try withFolder(t) { dir in
                try data.write(to: dir.appendingPathComponent(name), options: .atomic)
            }
            return
        case "s3":
            status = try await s3(t, "PUT", k, body: data).0
        case "webdav":
            status = try await send(t.url.string.trimmingCharacters(in: CharacterSet(charactersIn: "/")) + "/" + k, method: "PUT", headers: basic(t), body: data).0
        case "http":
            var h = basic(t)
            h["Content-Type"] = "application/octet-stream"
            t.headers.dict.forEach { h[$0] = $1.string }
            status = try await send(t.url.string.replacingOccurrences(of: "{name}", with: enc(name)),
                                    method: t.method.string.isEmpty ? "PUT" : t.method.string, headers: h, body: data).0
        case "server":
            status = try await server("/v1/backup/\(enc(t.remote.string))/\(enc(k))", method: "PUT", body: data).0
        default:
            throw AppError("Unknown destination")
        }
        guard (200..<300).contains(status) else { throw AppError("Upload failed (\(status))") }
    }

    static func list(_ t: J) async throws -> [String] {
        let dir = t.path.string.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        func matches(_ xml: String, _ pattern: String) -> [String] {
            let re = try! NSRegularExpression(pattern: pattern)
            return re.matches(in: xml, range: NSRange(xml.startIndex..., in: xml)).compactMap {
                Range($0.range(at: 1), in: xml).map { String(xml[$0]).removingPercentEncoding?.components(separatedBy: "/").last ?? "" }
            }.filter { $0.hasSuffix(".fbbackup") }
        }
        switch t.type.string {
        case "folder":
            return try withFolder(t) { try FileManager.default.contentsOfDirectory(atPath: $0.path).filter { $0.hasSuffix(".fbbackup") } }
        case "s3":
            let (_, d) = try await s3(t, "GET", "", query: [("list-type", "2"), ("prefix", dir.isEmpty ? "" : dir + "/")])
            return matches(String(decoding: d, as: UTF8.self), "<Key>([^<]+)</Key>")
        case "webdav":
            let (_, d) = try await send(t.url.string.trimmingCharacters(in: CharacterSet(charactersIn: "/")) + "/" + (dir.isEmpty ? "" : dir + "/"),
                                        method: "PROPFIND", headers: basic(t).merging(["Depth": "1"]) { $1 })
            return matches(String(decoding: d, as: UTF8.self), "<(?:\\w+:)?href>([^<]+)</(?:\\w+:)?href>")
        case "server":
            let (st, d) = try await server("/v1/backup/\(enc(t.remote.string))/?prefix=\(enc(dir))", method: "GET")
            return st == 200 ? J(data: d).array.map(\.string) : []
        default:
            return []
        }
    }

    static func remove(_ t: J, name: String) async throws {
        let k = key(t, name)
        switch t.type.string {
        case "folder": try withFolder(t) { try FileManager.default.removeItem(at: $0.appendingPathComponent(name)) }
        case "s3": _ = try await s3(t, "DELETE", k)
        case "webdav": _ = try await send(t.url.string.trimmingCharacters(in: CharacterSet(charactersIn: "/")) + "/" + k, method: "DELETE", headers: basic(t))
        case "server": _ = try await server("/v1/backup/\(enc(t.remote.string))/\(enc(k))", method: "DELETE")
        default: break
        }
    }

    static func test(_ t: J) async throws {
        let name = ".fluidbudgeting-test-\(Fmt.nowMs()).fbbackup"
        try await upload(t, name: name, data: Data("FluidBudgeting connection test".utf8))
        try? await remove(t, name: name)
    }

    // MARK: Files folder (security-scoped bookmark)

    static func bookmark(for url: URL) throws -> String {
        guard url.startAccessingSecurityScopedResource() else { throw AppError("No access to that folder") }
        defer { url.stopAccessingSecurityScopedResource() }
        return try url.bookmarkData(options: .minimalBookmark, includingResourceValuesForKeys: nil, relativeTo: nil).base64EncodedString()
    }

    private static func withFolder<T>(_ t: J, _ body: (URL) throws -> T) throws -> T {
        guard let b = Data(base64Encoded: t.bookmark.string) else { throw AppError("Pick the folder again") }
        var stale = false
        let url = try URL(resolvingBookmarkData: b, options: [], relativeTo: nil, bookmarkDataIsStale: &stale)
        guard url.startAccessingSecurityScopedResource() else { throw AppError("No access to that folder. Pick it again.") }
        defer { url.stopAccessingSecurityScopedResource() }
        var out: Result<T, Error>!
        var coordErr: NSError?
        NSFileCoordinator().coordinate(writingItemAt: url, options: [], error: &coordErr) { u in
            out = Result { try body(u) }
        }
        if let coordErr { throw coordErr }
        return try out.get()
    }

    // MARK: S3 (AWS Signature V4, path-style URLs)

    private static func hex(_ d: some Sequence<UInt8>) -> String { d.map { String(format: "%02x", $0) }.joined() }

    private static func s3(_ t: J, _ method: String, _ key: String, body: Data? = nil, query: [(String, String)] = []) async throws -> (Int, Data) {
        let region = t.region.string.isEmpty ? "us-east-1" : t.region.string
        let base = t.url.string.replacingOccurrences(of: "{region}", with: region).trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        let path = "/" + ([t.bucket.string] + (key.isEmpty ? [] : key.components(separatedBy: "/"))).map(enc).joined(separator: "/") + (key.isEmpty ? "/" : "")
        let q = query.sorted { $0.0 < $1.0 }.map { "\(enc($0.0))=\(enc($0.1))" }.joined(separator: "&")
        guard let host = URL(string: base)?.host(percentEncoded: false) else { throw AppError("Bad S3 address") }
        let df = DateFormatter()
        df.locale = Locale(identifier: "en_US_POSIX")
        df.timeZone = TimeZone(identifier: "UTC")
        df.dateFormat = "yyyyMMdd'T'HHmmss'Z'"
        let amz = df.string(from: Date())
        let date = String(amz.prefix(8))
        let payload = hex(SHA256.hash(data: body ?? Data()))
        let headers = ["host": host, "x-amz-content-sha256": payload, "x-amz-date": amz]
        let signed = headers.keys.sorted()
        let canon = [method, path, q, signed.map { "\($0):\(headers[$0]!)\n" }.joined(), signed.joined(separator: ";"), payload].joined(separator: "\n")
        let scope = "\(date)/\(region)/s3/aws4_request"
        let sts = ["AWS4-HMAC-SHA256", amz, scope, hex(SHA256.hash(data: Data(canon.utf8)))].joined(separator: "\n")
        var k = SymmetricKey(data: Data(HMAC<SHA256>.authenticationCode(for: Data(date.utf8), using: SymmetricKey(data: Data("AWS4\(t.secret.string)".utf8)))))
        for p in [region, "s3", "aws4_request"] {
            k = SymmetricKey(data: Data(HMAC<SHA256>.authenticationCode(for: Data(p.utf8), using: k)))
        }
        let sig = hex(HMAC<SHA256>.authenticationCode(for: Data(sts.utf8), using: k))
        var send = headers
        send.removeValue(forKey: "host")
        send["Authorization"] = "AWS4-HMAC-SHA256 Credential=\(t.access_key.string)/\(scope), SignedHeaders=\(signed.joined(separator: ";")), Signature=\(sig)"
        let urlStr = (URL(string: base).map { "\($0.scheme ?? "https")://\($0.host(percentEncoded: true) ?? host)\($0.port.map { ":\($0)" } ?? "")" } ?? base) + path + (q.isEmpty ? "" : "?" + q)
        return try await self.send(urlStr, method: method, headers: send, body: body)
    }
}
