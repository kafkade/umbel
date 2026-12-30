import Foundation
import Security

/// The app's own default Keychain access group (its application identifier), read from the
/// Keychain itself, so signed builds, unsigned simulator builds and CI all agree on it.
/// KafkadeKeychain requires a group on every item.
enum KeychainGroup {
    static func appDefault() -> String? {
        let probe: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: "com.kafkade.umbel.probe",
            kSecAttrAccount as String: "access-group",
            kSecUseDataProtectionKeychain as String: true,
            kSecReturnAttributes as String: true,
        ]
        var result: CFTypeRef?
        var status = SecItemCopyMatching(probe as CFDictionary, &result)
        if status == errSecItemNotFound {
            var add = probe
            add[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            add[kSecValueData as String] = Data([0])
            status = SecItemAdd(add as CFDictionary, &result)
        }
        guard status == errSecSuccess, let attributes = result as? [String: Any] else { return nil }
        return attributes[kSecAttrAccessGroup as String] as? String
    }
}
