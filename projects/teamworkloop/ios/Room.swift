import Foundation
import Network
import Security

struct Invitation: Codable {
  let host: String?
  let port: UInt16?
  let resumeV1: Bool?
  let cert: String
  let token: String

  var usesResume: Bool { resumeV1 ?? true }

  var certificate: SecCertificate? {
    let base64 = cert.split(separator: "\n").filter { !$0.hasPrefix("-----") }.joined()
    guard let bytes = Data(base64Encoded: base64) else { return nil }
    return SecCertificateCreateWithData(nil, bytes as CFData)
  }
}

struct Channel: Identifiable {
  let id: Int
  let title: String
  let parent: Int
  let source: Int?
  init?(_ row: [Any]) {
    guard row.count >= 3, let n = row[0] as? Int, let title = row[1] as? String,
      let parent = row[2] as? Int
    else { return nil }
    id = n
    self.title = title
    self.parent = parent
    source = row.count > 3 ? row[3] as? Int : nil
  }
}

struct Post: Identifiable {
  let id: Int
  let author: String
  let text: String
  let source: Int?
}

enum Event {
  case identity(String, [String])
  case list([Channel])
  case post(Int, Post, String?)
  case sync(delta: Bool)
  case cursor(String)
  case rejected
  case ready
  case failed(String)
}

// One serial queue owns the connection, frame buffer and embedded evaluator.
final class Room {
  private let queue = DispatchQueue(label: "teamworkloop.room")
  private let socket: NWConnection
  private let runtime: UnsafeMutableRawPointer
  private var buffer = Data()
  private var channels = [Int: Channel]()
  private var authenticated = false
  private let resuming: Bool
  private var waitingForSync = false
  private var waitingForStops = false
  private var historyReady = false
  private var hasCursor = false
  private var closed = false
  private let deliver: (Event) -> Void
  private let limit = 16 * 1024 * 1024

  init?(
    host: String, port: UInt16, invitation: Invitation, resuming: Bool, cursor: String?,
    deliver: @escaping (Event) -> Void
  ) {
    guard let cert = invitation.certificate, let port = NWEndpoint.Port(rawValue: port),
      invitation.token.range(of: "^[a-f0-9]{64}$", options: .regularExpression) != nil,
      let runtime = room_new(resuming)
    else { return nil }
    self.runtime = runtime
    self.resuming = resuming
    self.deliver = deliver
    let tls = NWProtocolTLS.Options()
    sec_protocol_options_set_tls_server_name(tls.securityProtocolOptions, "launch.local")
    sec_protocol_options_set_verify_block(
      tls.securityProtocolOptions,
      { _, trust, complete in
        let chain = sec_trust_copy_ref(trust).takeRetainedValue()
        guard SecTrustSetAnchorCertificates(chain, [cert] as CFArray) == errSecSuccess,
          SecTrustSetAnchorCertificatesOnly(chain, true) == errSecSuccess,
          // The launch host issues a self-signed certificate without serverAuth EKU.
          // Require its exact DER from the invitation, not any certificate from that issuer.
          SecTrustSetPolicies(chain, SecPolicyCreateBasicX509())
            == errSecSuccess,
          let leaf = (SecTrustCopyCertificateChain(chain) as? [SecCertificate])?.first,
          CFEqual(leaf, cert)
        else {
          complete(false)
          return
        }
        complete(SecTrustEvaluateWithError(chain, nil))
      }, queue)
    socket = NWConnection(host: NWEndpoint.Host(host), port: port, using: NWParameters(tls: tls))
    socket.stateUpdateHandler = { [weak self] state in
      guard let self else { return }
      switch state {
      case .ready:
        self.write(
          self.resuming
            ? "resume-v1 " + invitation.token + " " + (cursor ?? "-")
            : "desktop-v2 " + invitation.token)
        self.read()
      case .failed, .waiting: self.fail("Couldn’t connect. Check the host, network and invitation.")
      default: break
      }
    }
  }

  deinit {
    socket.cancel()
    room_free(runtime)
  }
  func start() { socket.start(queue: queue) }
  func close() {
    queue.async {
      self.closed = true
      self.socket.cancel()
    }
  }
  private func fail(_ text: String = "Connection lost. Reconnect to check delivery.") {
    guard !closed else { return }
    closed = true
    socket.cancel()
    deliver(.failed(text))
  }

  private func publishDirectory() -> Bool {
    var ids = [Int64](repeating: 0, count: channels.count)
    let count = room_publish(runtime, &ids, channels.count)
    guard count >= 0 else { return false }
    let visible = ids.prefix(count).compactMap { channels[Int($0)] }
    guard visible.count == count else { return false }
    deliver(.list(visible))
    return true
  }

  func send(_ text: String, in room: Int, request: String) {
    queue.async {
      guard !self.closed,
        room_can_send(self.runtime, Int64(room)),
        let frame = try? JSONSerialization.data(withJSONObject: [request, text, room]),
        frame.count <= self.limit
      else {
        self.fail("Unable to send. Check the conversation and message size.")
        return
      }
      self.write(frame)
    }
  }

  private func write(_ line: String) { write(Data(line.utf8)) }

  private func write(_ frame: Data) {
    var bytes = frame
    bytes.append(10)
    socket.send(
      content: bytes,
      completion: .contentProcessed { [weak self] error in
        if error != nil { self?.fail() }
      })
  }

  private func read() {
    socket.receive(minimumIncompleteLength: 1, maximumLength: 65536) {
      [weak self] data, _, done, error in
      guard let self, !self.closed else { return }
      if let data { self.buffer.append(data) }
      while let end = self.buffer.firstIndex(of: 10) {
        let bytes = self.buffer[..<end]
        guard bytes.count <= self.limit, !bytes.contains(0),
          String(validating: bytes, as: UTF8.self) != nil, self.receive(bytes)
        else {
          self.fail("Unable to read the room. Check the invitation and room version.")
          return
        }
        self.buffer.removeSubrange(...end)
      }
      if self.resuming && done && error == nil && !self.authenticated && self.buffer.isEmpty {
        self.closed = true
        self.socket.cancel()
        self.deliver(.rejected)
        return
      }
      if done || error != nil || self.buffer.count > self.limit { self.fail() } else { self.read() }
    }
  }

  private func receive(_ bytes: Data) -> Bool {
    guard let f = try? JSONSerialization.jsonObject(with: bytes) as? [Any],
      let kind = f.first as? String
    else { return false }
    if !authenticated {
      guard kind == "desktop-v2", f.count >= 4, let name = f[1] as? String,
        let people = f[2] as? [String], people.contains(name)
      else { return false }
      authenticated = true
      waitingForSync = resuming
      waitingForStops = f[3] as? Bool == true && f.contains { ($0 as? String) == "stop" }
      if waitingForStops { write("subscribe-stop") }
      deliver(.identity(name, people + (f[3] as? Bool == true ? ["assistant"] : [])))
      return true
    }
    if waitingForSync {
      guard kind == "sync", f.count == 2, let mode = f[1] as? String,
        mode == "delta" || mode == "reset"
      else { return false }
      waitingForSync = false
      deliver(.sync(delta: mode == "delta"))
      return true
    }
    switch kind {
    case "sync": return false
    case "cursor":
      guard resuming, f.count == 2, let value = f[1] as? String,
        UUID(uuidString: value) != nil
      else { return false }
      hasCursor = true
      deliver(.cursor(value))
    case "conversation":
      guard f.count >= 2, let row = f[1] as? [Any], row.count >= 5,
        let channel = Channel(row), let status = row[4] as? String
      else { return false }
      let staging = resuming && !historyReady
      guard room_update(
        runtime, Int64(channel.id), Int64(channel.parent), status == "open", channels[channel.id] != nil)
      else { return false }
      channels[channel.id] = channel
      if !staging { return publishDirectory() }
    case "message":
      // Timestamp, attachments and work updates can follow the conversation ID.
      guard f.count >= 7, let id = (f[1] as? [Any])?.last as? Int,
        let author = f[2] as? String, let text = f[3] as? String, let room = f[6] as? Int
      else { return false }
      let source = (f[4] as? [Any])?.last as? Int
      deliver(.post(room, Post(id: id, author: author, text: text, source: source), f[5] as? String))
    case "ready":
      guard !historyReady, !resuming || (hasCursor && publishDirectory()) else { return false }
      historyReady = true
      if !waitingForStops { deliver(.ready) }
    case "stops-ready":
      guard historyReady, waitingForStops else { return false }
      waitingForStops = false
      deliver(.ready)
    case "conflict": return false
    default: break
    }
    return true
  }
}

#if SIMULATOR_TEST && targetEnvironment(simulator)
  extension Room {
    // Exercise the real decoder and directory without opening another socket.
    static func checkFrames(_ invitation: Invitation) {
      var events = [Event]()
      let room = Room(
        host: "127.0.0.1", port: invitation.port!, invitation: invitation,
        resuming: true, cursor: nil, deliver: { events.append($0) })!
      func receive(_ line: String) -> Bool { room.receive(Data(line.utf8)) }

      precondition(receive(#"["desktop-v2","dan",["dan"],false]"#))
      precondition(receive(#"["sync","delta"]"#))
      events.removeAll()
      precondition(receive(#"["conversation",[65536,"Old",1,8,"archived",9],null]"#))
      precondition(receive(#"["conversation",[1,"Root",0,0,"open",0],null]"#))
      precondition(receive(#"["conversation",[65536,"Thread",1,8,"open",9],null]"#))
      precondition(events.isEmpty && !room_can_send(room.runtime, 65536))
      precondition(!receive(#"["ready"]"#))
      precondition(receive(#"["cursor","00000000-0000-0000-0000-000000000001"]"#))
      precondition(receive(#"["ready"]"#))
      guard events.count == 3, case .list(let rows) = events[1], case .ready = events[2],
        rows.map({ $0.id }) == [1, 65536], rows.last?.title == "Thread",
        room_can_send(room.runtime, 65536)
      else { preconditionFailure("Incomplete resume directory") }

      for suffix in ["", ",1710000000000,[]"] {
        let line = #"["message",["launch","message",2],"dan","Hi\u0000✅",["launch","message",1],"r",65536"#
        precondition(receive(line + suffix + "]"))
        guard case .post(65536, let post, "r") = events.last, post.id == 2, post.source == 1,
          post.author == "dan", post.text == "Hi\0✅"
        else { preconditionFailure("Misrouted message") }
      }
      precondition(receive(#"["conversation",[1,"Root",0,0,"archived",0],null]"#))
      guard case .list(let remaining) = events.last, remaining.isEmpty,
        !room_can_send(room.runtime, 65536)
      else { preconditionFailure("Archived parent still visible") }
    }
  }
#endif
