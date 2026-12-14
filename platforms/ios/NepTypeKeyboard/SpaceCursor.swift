import UIKit

/// Turns a finger held on Space into cursor steps: letters sideways, lines up and down.
struct CursorDrag {
    static let letterStep: CGFloat = 9
    static let lineStep: CGFloat = 26
    private var anchor: CGPoint
    init(at point: CGPoint) { anchor = point }

    /// Steps since the last call. Only the direction the finger mostly moved in counts, so a
    /// sideways slide that drifts a little never changes line.
    mutating func move(to point: CGPoint) -> (letters: Int, lines: Int) {
        let dx = point.x - anchor.x, dy = point.y - anchor.y
        if abs(dy) > abs(dx) {
            let lines = Int(dy / Self.lineStep)
            if lines != 0 { anchor = CGPoint(x: point.x, y: anchor.y + CGFloat(lines) * Self.lineStep) }
            return (0, lines)
        }
        let letters = Int(dx / Self.letterStep)
        if letters != 0 { anchor = CGPoint(x: anchor.x + CGFloat(letters) * Self.letterStep, y: point.y) }
        return (letters, 0)
    }
}

/// Moves the caret across known text.
///
/// Native text views count an offset in UTF-16 units, but web pages count whole letters, and a
/// Nepali letter is often several units. The keyboard cannot ask which, so the first time it
/// matters the caret crosses a single such letter, and where it lands shows how the app counts.
struct CaretJump {
    private var letters: [Character]
    private let direction: Int
    private var probe: Probe?
    private struct Probe { let before, after: String; let letter: Character; var waits = 0 }
    private(set) var finished = false

    /// `passed` is the text to cross, in reading order.
    init(across passed: String, direction: Int) {
        letters = direction > 0 ? Array(passed) : passed.reversed()
        self.direction = direction
    }

    /// The offset to move now. Call again with fresh text until `finished`.
    mutating func next(before: String, after: String, countsLetters: inout Bool?) -> Int {
        if let probe {
            let stayed = before == probe.before && after == probe.after
            if stayed, probe.waits < 3 { self.probe?.waits += 1; return 0 } // not reported yet
            self.probe = nil
            if !stayed, crossed(probe, before, after) {
                countsLetters = false
                letters.removeFirst()
            } else {
                countsLetters = true
                // A move past the end of the text is refused; any other went that many letters.
                let moved = stayed ? 0 : probe.letter.utf16.count
                if moved > letters.count { finished = true; return (letters.count - moved) * direction }
                letters.removeFirst(moved)
            }
        }
        if let countsLetters {
            finished = true
            return (countsLetters ? letters.count : units(letters[...])) * direction
        }
        let plain = letters.prefix { $0.utf16.count == 1 }
        if plain.count == letters.count { finished = true; return plain.count * direction }
        if !plain.isEmpty { letters.removeFirst(plain.count); return plain.count * direction }
        let letter = letters[0]
        probe = Probe(before: before, after: after, letter: letter)
        return letter.utf16.count * direction
    }

    private func units(_ letters: ArraySlice<Character>) -> Int { letters.reduce(0) { $0 + $1.utf16.count } }

    /// Whether the caret is now just past the probed letter. Apps report more or less text as the
    /// caret moves, so only the part both reads have counts, and a side with nothing left says nothing.
    private func crossed(_ probe: Probe, _ before: String, _ after: String) -> Bool {
        func sameEnd(_ a: String, _ b: String) -> Bool { let n = min(a.count, b.count); return n > 0 && a.suffix(n) == b.suffix(n) }
        func sameStart(_ a: String, _ b: String) -> Bool { let n = min(a.count, b.count); return n > 0 && a.prefix(n) == b.prefix(n) }
        if direction > 0 {
            let ahead = String(probe.after.dropFirst())
            return sameEnd(before, probe.before + String(probe.letter)) && (ahead.isEmpty || sameStart(after, ahead))
        }
        let ahead = String(probe.before.dropLast())
        return sameStart(after, String(probe.letter) + probe.after) && (ahead.isEmpty || sameEnd(before, ahead))
    }
}

/// Moves the caret to the line above or below.
///
/// iOS tells a keyboard only some of the text near the caret: often just the current sentence, and
/// nothing after the end of a line. So a move takes a few hops, reading the text again after each.
/// iOS also does not say where lines wrap on screen. The text is laid out here at a typical field
/// width: short lines are exact, and in a longer paragraph the caret moves by about one line.
struct LineMove {
    private enum Stage { case measuring, leaving, crossing, landing }
    private static let font = UIFont.systemFont(ofSize: 17)
    private let direction: Int
    private let width: CGFloat
    /// The horizontal place to aim for, kept across shorter lines.
    private(set) var column: CGFloat?
    private(set) var finished = false
    private var stage = Stage.measuring
    private var hops = 0
    /// The part of the caret's line read so far, the caret's place in it, and where it began.
    private var line = ""
    private var caret = 0
    private var origin = 0

    init(_ direction: Int, column: CGFloat?, width: CGFloat) {
        self.direction = direction
        self.column = column
        self.width = width
    }

    /// The text to cross now, forwards or backwards. Call again with fresh text until `finished`.
    /// With no line in that direction the caret ends at the start or end of the text.
    /// `readable` is false while the app has shown the keyboard no text at all.
    mutating func next(before: String, after: String, readable: Bool) -> (text: String, direction: Int) {
        hops += 1
        guard readable, hops <= 40 else { return finish() }
        let lineBefore = String(before.reversed().prefix { !$0.isNewline }.reversed())
        let lineAfter = String(after.prefix { !$0.isNewline })
        let atLineStart = lineBefore.isEmpty || lineBefore.count < before.count

        if stage == .crossing {
            // Nothing followed the last line, so the caret did not cross a line break.
            guard direction < 0 || before.isEmpty || before.last?.isNewline == true else { return finish() }
            stage = .landing
            line = ""
            caret = 0
        }
        if stage == .measuring || (stage == .landing && direction < 0) {
            // Read back to the start of the line, or far enough that it must have wrapped.
            line = lineBefore + line
            caret = lineBefore.utf16.count
            origin = line.utf16.count
            guard atLineStart || rows(line).count > 1 else { return go(to: 0) }
        }
        let rows = self.rows(line)
        switch stage {
        case .measuring where direction < 0:
            let x = column ?? Self.x(of: origin, in: rows[rows.count - 1], line)
            column = x
            if rows.count > 1 { return finish(at: Self.index(at: x, in: rows[rows.count - 2], line)) }
            if lineBefore.count == before.count { return finish(at: 0) }
            // Cross to the end of the line above.
            stage = .crossing
            let text = "\n" + (line as NSString).substring(to: caret)
            return (text, -1)
        case .landing where direction < 0:
            return finish(at: Self.index(at: column ?? 0, in: rows[rows.count - 1], line))
        case .measuring, .leaving:
            if stage == .measuring { column = column ?? Self.x(of: origin, in: rows[rows.count - 1], line) }
            stage = .leaving
            read(lineAfter)
            let known = self.rows(line)
            let current = known.lastIndex { $0.location <= origin } ?? 0
            if current + 1 < known.count { return finish(at: Self.index(at: column ?? 0, in: known[current + 1], line)) }
            if !lineAfter.isEmpty { return go(to: line.utf16.count) }
            // No text after the caret: a line break follows, or the text ends and this does nothing.
            stage = .crossing
            return ("\n", 1)
        default:
            read(lineAfter)
            let target = Self.index(at: column ?? 0, in: self.rows(line)[0], line)
            if lineAfter.isEmpty || target < line.utf16.count { return finish(at: target) }
            return go(to: target)
        }
    }

    /// Adds the text after the caret to what is known of the line.
    private mutating func read(_ lineAfter: String) {
        let known = (line as NSString).substring(to: caret) + lineAfter
        if known.utf16.count > line.utf16.count { line = known }
    }

    private mutating func go(to target: Int) -> (text: String, direction: Int) {
        let text = (line as NSString).substring(with: NSRange(location: min(caret, target), length: abs(target - caret)))
        let direction = target < caret ? -1 : 1
        caret = target
        return (text, direction)
    }
    private mutating func finish(at target: Int) -> (text: String, direction: Int) {
        finished = true
        return go(to: target)
    }
    private mutating func finish() -> (text: String, direction: Int) { finish(at: caret) }

    /// One line laid out in rows, as UTF-16 ranges. A wrapped row ends where the next begins.
    private func rows(_ line: String) -> [NSRange] {
        let length = line.utf16.count
        guard length > 0 else { return [NSRange(location: 0, length: 0)] }
        let setter = CTTypesetterCreateWithAttributedString(NSAttributedString(string: line, attributes: [.font: Self.font]))
        var rows: [NSRange] = [], start = 0
        while start < length {
            let count = min(max(1, CTTypesetterSuggestLineBreak(setter, start, Double(width))), length - start)
            rows.append(NSRange(location: start, length: count))
            start += count
        }
        return rows
    }

    private static func layout(_ row: NSRange, _ line: String) -> CTLine {
        CTLineCreateWithAttributedString(NSAttributedString(string: (line as NSString).substring(with: row), attributes: [.font: font]))
    }

    private static func x(of index: Int, in row: NSRange, _ line: String) -> CGFloat {
        CTLineGetOffsetForStringIndex(layout(row, line), min(index - row.location, row.length), nil)
    }

    /// The letter boundary nearest to `x`, never inside a Nepali letter or an emoji.
    private static func index(at x: CGFloat, in row: NSRange, _ line: String) -> Int {
        let layout = self.layout(row, line)
        var best = row.location, distance = CGFloat.infinity, position = 0
        func consider() {
            let d = abs(CTLineGetOffsetForStringIndex(layout, position, nil) - x)
            if d < distance { best = row.location + position; distance = d }
        }
        for letter in (line as NSString).substring(with: row) {
            consider()
            position += letter.utf16.count
        }
        // The end of a wrapped row is also the start of the next one, where the caret would show.
        if NSMaxRange(row) == line.utf16.count { consider() }
        return best
    }
}
