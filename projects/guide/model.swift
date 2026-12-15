import Foundation
import FoundationModels

@Generable
enum Route {
    case echoGuide
    case direct
}

@main
struct Guide {
    static func main() async {
        do {
            try await respond()
        } catch {
            FileHandle.standardError.write(Data("Guide failed: \(error.localizedDescription)\n".utf8))
            exit(1)
        }
    }

    static func respond() async throws {
        guard case .available = SystemLanguageModel.default.availability else {
            FileHandle.standardError.write(Data("Enable Apple Intelligence and wait for the model download.\n".utf8))
            exit(1)
        }
        let input = FileHandle.standardInput.readDataToEndOfFile()
        let args = try JSONDecoder().decode([String].self, from: input)
        guard (1...2).contains(args.count) else { exit(2) }
        let question = args[0]
        if args.count == 1 {
            let router = LanguageModelSession(instructions: """
                Select echoGuide for questions about running, testing or using the Echo or Mirror coworker demo.
                Select direct for everything else, including greetings and general knowledge.
                """)
            let route = try await router.respond(to: question, generating: Route.self,
                                                 options: .init(samplingMode: .greedy))
            if case .echoGuide = route.content {
                print("[\"docs\"]")
                return
            }
        }
        let instructions = args.count == 2
            ? "Answer briefly using only the supplied Echo guide. Copy commands exactly. If the guide lacks the answer, say so."
            : "Answer the user briefly in plain text."
        let prompt = args.count == 2 ? "Echo guide:\n\(args[1])\nQuestion:\n\(question)" : question
        let response = try await LanguageModelSession(instructions: instructions)
            .respond(to: prompt, options: .init(samplingMode: .greedy, maximumResponseTokens: 400))
        let output = try JSONEncoder().encode(["answer", response.content])
        FileHandle.standardOutput.write(output)
    }
}
