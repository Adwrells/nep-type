import Foundation

/// A completion the user tapped, and the letters typed for it, to bring them back after a wrong tap.
struct TappedCompletion {
    let value: String
    let typed: String

    private static func inWord(_ scalar: Unicode.Scalar) -> Bool {
        scalar.properties.isAlphabetic || (0x0900...0x0963).contains(scalar.value)
    }
    /// What to take out to go back to the letters; nil when the caret is no longer beside the word.
    func written(before: String?, after: String?) -> String? {
        if let next = after?.unicodeScalars.first, Self.inWord(next) { return nil }
        let context = Array((before ?? "").unicodeScalars)
        for text in [value + " ", value] {
            let scalars = Array(text.unicodeScalars)
            guard context.count >= scalars.count, context.suffix(scalars.count).elementsEqual(scalars) else { continue }
            if let previous = context.dropLast(scalars.count).last, Self.inWord(previous) { return nil }
            return text
        }
        return nil
    }
}

/// Where whole words from the engine go among the spellings of the typed letters.
enum Completions {
    /// The typed word, the first spelling and the best completion; the other spellings follow on the next pages.
    static func page(_ roman: String, spellings: [String], completions: [String], page: Int) -> [String] {
        guard let best = completions.first else { return [roman] + spellings.dropFirst(page * 2).prefix(2) }
        return page == 0 ? [roman] + spellings.prefix(1) + [best] : [roman] + spellings.dropFirst(page * 2 - 1).prefix(2)
    }

    static func pageCount(spellings: Int, completions: Int) -> Int { max(1, (spellings + min(completions, 1) + 1) / 2) }

    /// The start of `value` that the spellings of the typed letters already show, in whole written letters.
    static func typedPart(of value: String, spellings: [String]) -> String {
        let longest = spellings.map { zip($0, value).prefix { $0 == $1 }.count }.max() ?? 0
        var part = value.prefix(longest)
        // A half letter is drawn together with the next one, so never cut between them.
        while let last = part.unicodeScalars.last, [0x094D, 0x200C, 0x200D].contains(last.value) { part.removeLast() }
        return String(part)
    }
}
