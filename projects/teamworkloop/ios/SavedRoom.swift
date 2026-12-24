import Foundation
import Security

struct SavedRoom: Codable {
  let host: String
  let port: String
  let invitation: Invitation

  private static var query: [String: Any] {
    [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: Bundle.main.bundleIdentifier!,
      kSecAttrAccount as String: "room",
    ]
  }

  static func load() -> SavedRoom? {
    var request = query
    request[kSecReturnData as String] = true
    var item: CFTypeRef?
    guard SecItemCopyMatching(request as CFDictionary, &item) == errSecSuccess,
      let data = item as? Data
    else { return nil }
    return try? JSONDecoder().decode(Self.self, from: data)
  }

  func save() -> Bool {
    guard let data = try? JSONEncoder().encode(self) else { return false }
    let attrs: [String: Any] = [
      kSecValueData as String: data,
      kSecAttrAccessible as String: kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
    ]
    let status = SecItemUpdate(Self.query as CFDictionary, attrs as CFDictionary)
    if status == errSecItemNotFound {
      return SecItemAdd(Self.query.merging(attrs) { _, new in new } as CFDictionary, nil)
        == errSecSuccess
    }
    return status == errSecSuccess
  }

  static func forget() -> Bool {
    let status = SecItemDelete(query as CFDictionary)
    return status == errSecSuccess || status == errSecItemNotFound
  }
}
