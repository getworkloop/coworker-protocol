import SwiftUI

enum MessageText {
  private static let links = try? NSDataDetector(
    types: NSTextCheckingResult.CheckingType.link.rawValue)
  private static let mentions = try? NSRegularExpression(pattern: #"(?<![\w@])@[\w-]+"#)

  static func format(_ text: String) -> AttributedString {
    var result =
      (try? AttributedString(
        markdown: text, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace)))
      ?? AttributedString(text)
    let plain = String(result.characters)
    let whole = NSRange(plain.startIndex..., in: plain)
    func indices(_ match: NSTextCheckingResult) -> Range<AttributedString.Index>? {
      guard let swift = Range(match.range, in: plain) else { return nil }
      return Range(swift, in: result)
    }
    for match in links?.matches(in: plain, range: whole) ?? [] {
      guard let range = indices(match),
        result[range].runs.allSatisfy({
          $0.link == nil && $0.inlinePresentationIntent?.contains(.code) != true
        })
      else { continue }
      result[range].link = match.url
    }
    for match in mentions?.matches(in: plain, range: whole) ?? [] {
      guard let range = indices(match),
        result[range].runs.allSatisfy({
          $0.link == nil && $0.inlinePresentationIntent?.contains(.code) != true
        })
      else { continue }
      result[range].foregroundColor = .indigo
      result[range].backgroundColor = Color.indigo.opacity(0.10)
    }
    for run in result.runs {
      if let url = run.link, !["https", "http"].contains(url.scheme?.lowercased() ?? "") {
        result[run.range].link = nil
      }
    }
    return result
  }
}
