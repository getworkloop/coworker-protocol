import Foundation
import FoundationModels

struct Request: Decodable {
    let id: String
    let key: String
    let instructions: String
    let prompt: String
}
struct Response: Encodable {
    let id: String
    let text: String?
    let error: String?
}
@main struct Host {
    static func main() async {
        var sessions: [String: (String, LanguageModelSession)] = [:]
        while let line = readLine() {
            var id = ""
            do {
                let request = try JSONDecoder().decode(Request.self, from: Data(line.utf8))
                id = request.id
                guard SystemLanguageModel.default.isAvailable else {
                    throw HostError.unavailable
                }
                let session: LanguageModelSession
                if let existing = sessions[request.key] {
                    guard existing.0 == request.instructions else { throw HostError.instructionsChanged }
                    session = existing.1
                } else {
                    session = LanguageModelSession(instructions: request.instructions)
                    sessions[request.key] = (request.instructions, session)
                }
                let result = try await session.respond(to: request.prompt)
                emit(Response(id: id, text: result.content, error: nil))
            } catch {
                emit(Response(id: id, text: nil, error: String(describing: error)))
            }
        }
    }
    static func emit(_ response: Response) {
        if let data = try? JSONEncoder().encode(response), let text = String(data: data, encoding: .utf8) {
            print(text)
            fflush(stdout)
        }
    }
    enum HostError: Error { case unavailable, instructionsChanged }
}
