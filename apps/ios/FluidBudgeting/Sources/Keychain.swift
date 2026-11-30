import Foundation
import LocalAuthentication
import Security

/// Small Keychain helpers. The biometric unlock token is stored with
/// `.biometryCurrentSet`, so enrolling a new face or finger invalidates it,
/// and `WhenPasscodeSetThisDeviceOnly`, so it never leaves this device or a backup.
enum Keychain {
    private static let service = "io.github.lin8x.fluidbudgeting"
    private static let bioAccount = "unlock-token"

    static func get(_ account: String) -> String? {
        let q: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecReturnData as String: true,
        ]
        var out: CFTypeRef?
        guard SecItemCopyMatching(q as CFDictionary, &out) == errSecSuccess, let d = out as? Data else { return nil }
        return String(decoding: d, as: UTF8.self)
    }

    static func set(_ account: String, _ value: String) {
        let base: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        SecItemDelete(base as CFDictionary)
        var add = base
        add[kSecValueData as String] = Data(value.utf8)
        add[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        SecItemAdd(add as CFDictionary, nil)
    }

    static var hasBiometric: Bool {
        let ctx = LAContext()
        ctx.interactionNotAllowed = true
        let q: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: bioAccount,
            kSecUseAuthenticationContext as String: ctx,
        ]
        let s = SecItemCopyMatching(q as CFDictionary, nil)
        return s == errSecSuccess || s == errSecInteractionNotAllowed
    }

    static func saveBiometric(_ token: String) throws {
        deleteBiometric()
        var err: Unmanaged<CFError>?
        guard let access = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly, .biometryCurrentSet, &err) else {
            throw AppError("Couldn't protect the unlock key")
        }
        let q: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: bioAccount,
            kSecAttrAccessControl as String: access,
            kSecValueData as String: Data(token.utf8),
        ]
        let s = SecItemAdd(q as CFDictionary, nil)
        guard s == errSecSuccess else { throw AppError("Keychain error \(s)") }
    }

    static func readBiometric(reason: String) async throws -> String {
        try await withCheckedThrowingContinuation { cont in
            DispatchQueue.global(qos: .userInitiated).async {
                let ctx = LAContext()
                ctx.localizedReason = reason
                let q: [String: Any] = [
                    kSecClass as String: kSecClassGenericPassword,
                    kSecAttrService as String: service,
                    kSecAttrAccount as String: bioAccount,
                    kSecReturnData as String: true,
                    kSecUseAuthenticationContext as String: ctx,
                ]
                var out: CFTypeRef?
                let s = SecItemCopyMatching(q as CFDictionary, &out)
                if s == errSecSuccess, let d = out as? Data {
                    cont.resume(returning: String(decoding: d, as: UTF8.self))
                } else if s == errSecItemNotFound {
                    cont.resume(throwing: AppError("Face ID unlock was reset. Use your passphrase."))
                } else {
                    cont.resume(throwing: AppError("Couldn't unlock"))
                }
            }
        }
    }

    static func deleteBiometric() {
        let q: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: bioAccount,
        ]
        SecItemDelete(q as CFDictionary)
    }
}
