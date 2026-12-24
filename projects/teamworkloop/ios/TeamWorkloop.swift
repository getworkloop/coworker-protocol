import SwiftUI
import UniformTypeIdentifiers

@main
struct TeamWorkloop: App {
  var body: some Scene { WindowGroup { Channels() } }
}

@MainActor @Observable
final class Session {
  var host = ""
  var port = "8142"
  var invitation: Invitation?
  var status = ""
  var ready = false
  var name = ""
  var members = [String]()
  var channels = [Channel]()
  var path = [Int]()
  var posts = [Int: [Post]]()
  var drafts = [Int: String]()
  var pending = [Int: String]()
  private var connection: Room?
  private var retry: Task<Void, Never>?
  private var attempts = 0
  #if SIMULATOR_TEST && targetEnvironment(simulator)
    var baseline = 0
    var dropped: TimeInterval?
    var started: TimeInterval?
    var visible = [Int]()
    var anchor: Int?
    var testMode: String? { ProcessInfo.processInfo.environment["TEST_REPLAY"] }
    func mark(_ file: String, _ value: String = "") {
      try! Data(value.utf8).write(
        to: URL.documentsDirectory.appending(path: file), options: .atomic)
    }
    func dropForTest(_ id: Int) async {
      guard testMode != nil, started == nil, posts[id]?.count == 20 else { return }
      try? await Task.sleep(for: .milliseconds(600))
      guard let first = visible.first, first != posts[id]?.first?.id,
        !visible.contains(posts[id]!.last!.id)
      else {
        mark("failure", "scroll")
        return
      }
      anchor = first
      drafts[id] = "Unsent draft"
      baseline = received
      dropped = ProcessInfo.processInfo.systemUptime
      recover("Simulated connection drop")
      send(id)
      precondition(!ready && pending.isEmpty && path == [id])
      mark("offline")
      if ProcessInfo.processInfo.environment["TEST_HOLD"] == "1" {
        retry?.cancel()
        retry = nil
        let go = URL.documentsDirectory.appending(path: "go")
        while !FileManager.default.fileExists(atPath: go.path) {
          if Task.isCancelled { return }
          try? await Task.sleep(for: .milliseconds(50))
        }
        connect()
      }
    }
    func checkSend(_ id: Int) {
      guard let dropped, let started, let testMode, ready, pending.isEmpty,
        drafts[id] == "Unsent draft"
      else { return }
      let now = ProcessInfo.processInfo.systemUptime
      let elapsed = Int((now - started) * 1000)
      let total = Int((now - dropped) * 1000)
      Task {
        try? await Task.sleep(for: .milliseconds(450))
        let messages = posts[id] ?? []
        guard path == [id], visible.first == anchor, messages.count == 22,
          Set(messages.map(\.id)).count == 22, messages.suffix(2).map(\.text) == ["one", "two"],
          received == (testMode == "delta" ? 2 : baseline + 2), drafts[id] == "Unsent draft"
        else {
          mark(
            "failure",
            "visible \(visible) anchor \(String(describing: anchor)) count \(messages.count) received \(received)"
          )
          return
        }
        mark(
          "timing",
          "\(elapsed) ms reconnect, \(total) ms since drop, \(received) frames, visible post \(anchor!)"
        )
        send(id)
      }
    }
  #endif
  // Keep the last readable view while the server replays a fresh, authorized history.
  private var cursor: String?
  private struct Replay {
    var cursor: String?
    var delta = false
    var channels = [Channel]()
    var posts = [Int: [Post]]()
  }
  @ObservationIgnored private var replay: Replay?
  var showingRoom: Bool { ready || !channels.isEmpty }
  var received = 0
  private var resumeAllowed = false
  private var legacySession = false
  var retrying: Bool { retry != nil }
  var saveFailed = false
  var uncertain = Set<Int>()

  func importInvitation(_ data: Data) {
    guard let ticket = try? JSONDecoder().decode(Invitation.self, from: data),
      ticket.certificate != nil,
      ticket.token.range(of: "^[a-f0-9]{64}$", options: .regularExpression) != nil,
      (ticket.host == nil && ticket.port == nil)
        || (ticket.host?.isEmpty == false && (ticket.port ?? 0) > 0)
    else {
      status = "Choose your .workloopgraph or .invite file."
      return
    }
    forget()
    invitation = ticket
    if let address = ticket.host, let number = ticket.port {
      host = address
      port = String(number)
      connect()
    }
  }

  func restore() {
    guard connection == nil, retry == nil, invitation == nil, let saved = SavedRoom.load() else {
      return
    }
    host = saved.host
    port = saved.port
    invitation = saved.invitation
    resumeAllowed = true
    connect()
  }

  func forget() {
    retry?.cancel()
    retry = nil
    resumeAllowed = false
    legacySession = false
    attempts = 0
    uncertain.removeAll()
    disconnect()
    if !SavedRoom.forget() { status = "Couldn’t remove the saved invitation. Try again." }
  }

  private func recover(_ reason: String) {
    if showingRoom { resumeAllowed = true }
    uncertain.formUnion(pending.keys)
    disconnect(reason)
    guard resumeAllowed, attempts < 5 else { return }
    let delay = 1 << attempts
    attempts += 1
    status = "Offline · Retrying shortly…"
    retry = Task { [weak self] in
      do { try await Task.sleep(for: .seconds(delay)) } catch { return }
      self?.retry = nil
      self?.connect()
    }
  }
  private var generation = UUID()
  var connecting: Bool { connection != nil && !ready }

  func retryNow() {
    guard !ready, connection == nil else { return }
    retry?.cancel()
    retry = nil
    attempts = 0
    connect()
  }

  func connect() {
    guard connection == nil, retry == nil else { return }
    guard let invitation, let number = UInt16(port), number > 0, !host.isEmpty else {
      status = "Enter a host, port and invitation."
      return
    }
    #if SIMULATOR_TEST && targetEnvironment(simulator)
      if dropped != nil { started = ProcessInfo.processInfo.systemUptime }
    #endif
    let key = UUID()
    generation = key
    let useResume = invitation.usesResume && !legacySession
    connection = Room(host: host, port: number, invitation: invitation,
      resuming: useResume, cursor: cursor) {
      [weak self] event in
      DispatchQueue.main.async {
        guard let self, self.generation == key else { return }
        self.receive(event)
      }
    }
    guard let connection else {
      status = "Check your invitation and port."
      return
    }
    received = 0
    replay = channels.isEmpty && !useResume ? nil : Replay()
    status = replay == nil ? "Connecting…" : "Reconnecting…"
    connection.start()
  }

  func disconnect(_ reason: String = "") {
    generation = UUID()
    connection?.close()
    connection = nil
    ready = false
    replay = nil
    status = reason
    pending = [:]
    if reason.isEmpty {
      cursor = nil
      name = ""
      members = []
      path = []
      posts = [:]
      channels = []
      invitation = nil
      drafts = [:]
    }
  }

  func receive(_ event: Event) {
    switch event {
    case .rejected:
      // A legacy host may close on the new greeting. Reauthenticate from scratch.
      guard invitation?.usesResume == true, !legacySession else {
        forget()
        status = "The host closed the connection before sign-in. Check your invitation."
        return
      }
      // Keep the invitation preference intact so a later launch can use an upgraded host.
      legacySession = true
      disconnect("Retrying with full history…")
      cursor = nil
      connect()
    case .sync(let delta):
      guard replay != nil, !delta || cursor != nil else {
        forget()
        status = "The room could not restore your history."
        return
      }
      replay?.delta = delta
      if !delta && cursor != nil {
        cursor = nil
        posts = [:]
        channels = []
        path = []
      }
    case .cursor(let value):
      if replay != nil { replay?.cursor = value } else { cursor = value }
    case .identity(let who, let people):
      guard name.isEmpty || who == name else {
        forget()
        status = "The room identity changed. Choose your invitation again."
        return
      }
      members = Set(people).subtracting([who]).sorted()
      name = who
      status = replay == nil ? "Loading conversations…" : "Catching up…"
    case .list(let rows):
      if replay != nil {
        replay?.channels = rows
        return
      }
      channels = rows
      if let id = path.last, !rows.contains(where: { $0.id == id }) { path = [] }
    case .ready:
      guard !ready, let invitation else { return }
      saveFailed = !SavedRoom(host: host, port: port, invitation: invitation).save()
      attempts = 0
      resumeAllowed = true
      ready = true
      if let fresh = replay {
        channels = fresh.channels
        // Install the batch and its boundary together on the main actor.
        let authorized = Set(channels.map(\.id))
        if fresh.delta {
          posts = posts.filter { authorized.contains($0.key) }
          for (id, batch) in fresh.posts where authorized.contains(id) {
            // A live post may have arrived just before its cursor was lost.
            var known = Set((posts[id] ?? []).map(\.id))
            posts[id, default: []].append(contentsOf: batch.filter { known.insert($0.id).inserted })
          }
        } else {
          posts = fresh.posts
        }
        drafts = drafts.filter { authorized.contains($0.key) }
        uncertain.formIntersection(authorized)
        cursor = fresh.cursor
        replay = nil
        path = Array(path.prefix { id in channels.contains { $0.id == id } })
      }
      status = ""
      #if SIMULATOR_TEST && targetEnvironment(simulator)
        if let testMode, let thread = channels.first(where: { $0.title == testMode }) {
          if started == nil { path = [thread.id] }
          return
        }
        if host == "127.0.0.1", ProcessInfo.processInfo.environment["TEST_PORT"] == port,
          let parent = channels.first(where: { $0.title == "#engineering" }),
          let id = channels.first(where: { $0.title == "Mobile check" && $0.parent == parent.id })?
            .id,
          posts[id]?.first?.text
            == "Can you see **this thread** on your phone? @randall [Open Workloop](https://getworkloop.com)"
        {
          precondition(members.contains("dan") && members.contains("assistant"))
          let formatted = MessageText.format(posts[id]!.first!.text)
          precondition(formatted.runs.contains { $0.link?.host == "getworkloop.com" })
          precondition(
            formatted.runs.contains {
              $0.inlinePresentationIntent?.contains(.stronglyEmphasized) == true
            })
          precondition(formatted.runs.contains { $0.foregroundColor != nil })
          if posts[id]?.last?.text == "Got it on Desktop." {
            precondition(!saveFailed && posts[id]?.count == 3)
            if path == [id] {
              precondition(drafts[id] == "Unsent draft")
              drafts[id] = nil
              try? Data().write(to: URL.documentsDirectory.appending(path: "reconnected"))
              return
            }
            precondition(SavedRoom.forget() && SavedRoom.load() == nil)
            try? Data().write(to: URL.documentsDirectory.appending(path: "replayed"))
          } else if posts[id]?.count == 1 {
            path = [id]
            drafts[id] = "Sent from iPhone Simulator ✅"
            send(id)
          }
        }
      #endif
    case .post(let id, let post, let receipt):
      if !ready {
        received += 1
        if received == 1 || received % 25 == 0 {
          status = "Syncing · \(received) messages received"
        }
        if replay != nil {
          replay?.posts[id, default: []].append(post)
          return
        }
      }
      posts[id, default: []].append(post)
      if let receipt, receipt == pending[id] {
        pending[id] = nil
        drafts[id] = nil
        #if SIMULATOR_TEST && targetEnvironment(simulator)
          if testMode != nil && post.text == "Unsent draft" { mark("receipt") }
        #endif
      }
      #if SIMULATOR_TEST && targetEnvironment(simulator)
        if ready, post.text == "Got it on Desktop.", path == [id], pending[id] == nil,
          posts[id]?.count == 3, posts[id]?[1].author == name
        {
          precondition(!saveFailed && SavedRoom.load()?.port == port)
          drafts[id] = "Unsent draft"
          try? Data().write(to: URL.documentsDirectory.appending(path: "received"))
          recover("Simulated connection drop")
          precondition(!ready && showingRoom && path == [id] && posts[id]?.count == 3)
          send(id)
          precondition(pending.isEmpty && drafts[id] == "Unsent draft")
        }
      #endif
    case .failed(let reason): recover(reason)
    }
  }

  func send(_ id: Int) {
    guard ready, pending[id] == nil, let text = drafts[id],
      !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    else { return }
    let key = UUID().uuidString
    uncertain.remove(id)
    pending[id] = key
    connection?.send(text, in: id, request: key)
  }
}

struct SyncStatus: View {
  let room: Session
  var body: some View {
    if !room.ready {
      HStack(spacing: 10) {
        if room.connecting {
          ProgressView().controlSize(.small)
        } else {
          Image(systemName: "wifi.slash")
        }
        Text(room.status)
        Spacer()
        if !room.connecting {
          Button("Retry now") { room.retryNow() }
        }
      }.font(.footnote).padding(.horizontal).padding(.vertical, 10).background(.bar)
    }
  }
}

struct Channels: View {
  @State private var room = Session()
  @State private var picking = false
  var body: some View {
    @Bindable var room = room
    NavigationStack(path: $room.path) {
      Group {
        if room.showingRoom {
          List(room.channels) { channel in
            NavigationLink(value: channel.id) {
              HStack(spacing: 12) {
                Image(systemName: channel.parent == 0 ? "number" : "arrow.turn.down.right")
                  .foregroundStyle(.secondary).frame(width: 20)
                Text(
                  channel.title.hasPrefix("#") && channel.parent == 0
                    ? String(channel.title.dropFirst()) : channel.title
                )
                .fontWeight(channel.parent == 0 ? .semibold : .regular)
              }.padding(.leading, channel.parent == 0 ? 0 : 26).padding(.vertical, 5)
            }
          }
          .listStyle(.plain)
          .toolbar {
            Menu(room.name, systemImage: "person.crop.circle") {
              Button("Disconnect and forget room", role: .destructive) { room.forget() }
            }
          }
        } else {
          Form {
            Section("TeamWorkloop room") {
              TextField("Host name or IP address", text: $room.host)
                .textInputAutocapitalization(.never).autocorrectionDisabled()
              TextField("Port", text: $room.port).keyboardType(.numberPad)
              Button(
                room.invitation == nil ? "Choose invitation…" : "Replace invitation…",
                systemImage: "key"
              ) { picking = true }
            }.disabled(room.connecting || room.retrying)
            Section {
              if room.connecting || room.retrying {
                Button("Cancel and forget room") { room.forget() }
              } else {
                Button("Connect") { room.connect() }.disabled(
                  room.invitation == nil || room.host.isEmpty)
              }
            } footer: {
              Text(room.status)
              if !room.connecting && !room.retrying && room.invitation != nil {
                Button("Forget room") { room.forget() }
              }
            }
          }.fileImporter(isPresented: $picking, allowedContentTypes: [.data]) { result in
            guard let url = try? result.get() else { return }
            let granted = url.startAccessingSecurityScopedResource()
            defer { if granted { url.stopAccessingSecurityScopedResource() } }
            guard let data = try? Data(contentsOf: url) else {
              room.status = "Couldn’t open the invitation."
              return
            }
            room.importInvitation(data)
          }
        }
      }
      .safeAreaInset(edge: .top) {
        if room.showingRoom { SyncStatus(room: room) }
        if room.ready && room.saveFailed {
          Text("Couldn’t save the invitation on this device.").font(.footnote)
        }
      }
      .navigationTitle(room.showingRoom ? "Channels" : "TeamWorkloop")
      .navigationDestination(for: Int.self) { id in Conversation(room: room, id: id) }
    }
    #if SIMULATOR_TEST && targetEnvironment(simulator)
      .task {
        guard let port = ProcessInfo.processInfo.environment["TEST_PORT"] else { return }
        guard UInt16(port) != nil else { return }
        let file = URL.documentsDirectory.appending(path: "fixture.invite")
        guard FileManager.default.fileExists(atPath: file.path) else {
          room.restore()
          return
        }
        guard let data = try? Data(contentsOf: file),
          let fixture = try? JSONDecoder().decode(Invitation.self, from: data),
          fixture.host == "127.0.0.1", fixture.port == UInt16(port)
        else { return }
        try? FileManager.default.removeItem(at: file)
        await Task.detached { Room.checkFrames(fixture) }.value
        room.importInvitation(data)
      }
    #else
      .task { room.restore() }
    #endif
  }
}

struct Conversation: View {
  @Bindable var room: Session
  let id: Int
  var body: some View {
    let posts = room.posts[id] ?? []
    #if SIMULATOR_TEST && targetEnvironment(simulator)
      ScrollViewReader { proxy in
        thread(posts)
          .onScrollTargetVisibilityChange(idType: Int.self) { room.visible = $0.sorted() }
          .task {
            if room.testMode != nil, posts.count == 20 {
              try? await Task.sleep(for: .milliseconds(500))
              proxy.scrollTo(posts[4].id, anchor: .top)
              await room.dropForTest(id)
            }
          }
      }
    #else
      thread(posts)
    #endif
  }
  private var canSend: Bool {
    room.ready && !(room.drafts[id] ?? "").trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
  }

  private func thread(_ posts: [Post]) -> some View {
    ScrollView {
      LazyVStack(alignment: .leading, spacing: 20) {
        ForEach(posts) { post in
          HStack(alignment: .top, spacing: 12) {
            Text(post.author.prefix(1).uppercased()).font(.headline)
              .frame(width: 36, height: 36)
              .background(
                post.author == room.name ? Color.indigo : Color.teal,
                in: RoundedRectangle(cornerRadius: 11)
              )
              .foregroundStyle(.white)
            VStack(alignment: .leading, spacing: 4) {
              Text(post.author).font(.headline)
              if let source = post.source, let parent = posts.first(where: { $0.id == source }) {
                Text(MessageText.format(parent.text)).font(.subheadline).lineLimit(2)
                  .foregroundStyle(.secondary)
              }
              Text(MessageText.format(post.text)).textSelection(.enabled)
              ForEach(room.channels.filter { $0.parent == id && $0.source == post.id }) { thread in
                NavigationLink(value: thread.id) {
                  Label(thread.title, systemImage: "bubble.left.and.bubble.right")
                }.font(.subheadline)
              }
            }
          }.frame(maxWidth: .infinity, alignment: .leading)
        }
      }.scrollTargetLayout().padding()
    }
    .defaultScrollAnchor(.bottom)
    .defaultScrollAnchor(.top, for: .alignment)
    .navigationTitle(room.channels.first(where: { $0.id == id })?.title ?? "")
    .navigationBarTitleDisplayMode(.inline)
    .toolbar {
      let children = room.channels.filter { $0.parent == id }
      if !children.isEmpty {
        Menu("Threads", systemImage: "bubble.left.and.bubble.right") {
          ForEach(children) { child in Button(child.title) { room.path.append(child.id) } }
        }
      } else if let parent = room.channels.first(where: { $0.id == id })?.parent, parent != 0,
        room.path.count == 1
      {
        Button("Channel", systemImage: "number") { room.path = [parent] }
      }
    }
    .safeAreaInset(edge: .top) {
      SyncStatus(room: room)
      if room.uncertain.contains(id) {
        Text("Delivery unconfirmed. Check the history before resending.").font(.footnote).padding(8)
      }
    }
    .safeAreaInset(edge: .bottom) {
      HStack(alignment: .bottom) {
        TextField(
          "Message", text: Binding(get: { room.drafts[id] ?? "" }, set: { room.drafts[id] = $0 }),
          axis: .vertical
        )
        .lineLimit(1...6).padding(11).background(
          .background, in: RoundedRectangle(cornerRadius: 18)
        )
        .disabled(room.pending[id] != nil)
        Menu {
          ForEach(room.members, id: \.self) {
            name in
            Button("@" + name) {
              let draft = room.drafts[id] ?? ""
              room.drafts[id] =
                draft + (draft.isEmpty || draft.last?.isWhitespace == true ? "" : " ") + "@" + name
                + " "
            }
          }
        } label: {
          Image(systemName: "at").font(.title3).frame(width: 44, height: 44)
        }.accessibilityLabel("Mention").disabled(room.pending[id] != nil || room.members.isEmpty)
        if room.pending[id] != nil {
          ProgressView().padding()
        } else {
          Button {
            room.send(id)
          } label: {
            Image(systemName: "arrow.up.circle.fill").font(.largeTitle).frame(width: 44, height: 44)
          }.accessibilityLabel("Send")
            .disabled(!canSend)
            #if SIMULATOR_TEST && targetEnvironment(simulator)
              .onChange(of: canSend) { _, enabled in
                if enabled { room.checkSend(id) }
              }
            #endif
        }
      }.padding(12).background(.bar)
    }
  }
}
