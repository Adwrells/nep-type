import Foundation

/// Swift transport and value semantics; Rust owns composition and context state.
/// Each change crosses to Rust once. Reads come from the cached reply, so they
/// are free to use in loops and while drawing.
public struct InputSession: Sendable {
    private var payload = Data("{}".utf8)
    public private(set) var roman = ""
    public private(set) var context: [String] = []
    public private(set) var selection = 0
    public private(set) var language = TypingLanguage.nepali
    public private(set) var candidates: [String] = []
    public private(set) var markedText = ""
    /// Roman letters after the caret; zero unless a finished word was taken up again.
    public private(set) var tail = 0
    /// True while the word continues a Nepali word that was already in the text.
    public private(set) var continuesNepali = false
    /// True inside `code` opened in an earlier word, where everything stays as typed.
    public private(set) var inCode = false
    public init(engine: Transliterator = Transliterator()) { _ = engine }
    public var isComposing: Bool { !roman.isEmpty }
    public var romanBeforeCaret: String { String(roman.dropLast(tail)) }
    private mutating func change(_ action: [String:Any]) -> [String:Any] {
        let r=RustEngine.query(["op":"session","state":RustEngine.decode(payload),"actions":[action]]) as! [String:Any]
        let state=r["state"] as! [String:Any]
        payload=RustEngine.encode(state)
        roman=state["roman"] as! String
        context=state["context"] as! [String]
        selection=state["selection"] as! Int
        tail=state["tail"] as! Int
        continuesNepali=state["original"] is [Any]
        inCode=state["code_before_token"] as! Bool
        language=RustEngine.language(state["mode"] as! Int)
        candidates=r["candidates"] as! [String]
        markedText=r["markedText"] as! String
        return (r["trace"] as! [[String:Any]]).first!
    }
    public mutating func append(_ text: String) -> Bool { change(["op":"append","text":text])["accepted"] as! Bool }
    /// Continues a word already in the text, with the caret between `before` and `after`.
    /// `typed` is the Roman typed for it, if known.
    public mutating func resume(before: String, after: String, typed: String = "") -> Bool { change(["op":"resume","before":before,"after":after,"typed":typed])["accepted"] as! Bool }
    public mutating func backspace() -> Bool { change(["op":"backspace"])["accepted"] as! Bool }
    public mutating func cycle(_ delta: Int) { _ = change(["op":"cycle","delta":delta]) }
    public mutating func select(_ value: String) -> Bool { change(["op":"select","text":value])["accepted"] as! Bool }
    /// Accepts a tapped completion and keeps the sentence. False, with nothing changed, when it was not on offer.
    public mutating func complete(_ value: String) -> Bool { change(["op":"complete","text":value])["accepted"] as! Bool }
    public mutating func commit(keepContext: Bool = false, keepLiteralState: Bool = false) -> String? { change(["op":"commit","keepContext":keepContext,"keepLiteralState":keepLiteralState])["result"] as? String }
    public mutating func cancel() -> String? { change(["op":"cancel"])["result"] as? String }
    public mutating func reset() { _ = change(["op":"reset"]) }
    public mutating func setLanguage(_ value: TypingLanguage) { _ = change(["op":"setMode","mode":RustEngine.mode(value)]) }
    public mutating func toggleLanguage() { setLanguage(language == .nepali ? .english : .nepali) }
}

/// The Roman or Nepali word the caret touches. Rust decides what belongs to it.
public struct TouchedWord: Equatable, Sendable {
    public let before: String
    public let after: String
    /// False inside emails, links, paths and code, where letters go in as typed.
    public let editable: Bool
    public var text: String { before + after }
    /// Nil between words and in mixed-script words.
    public init?(before: String?, after: String?) {
        guard let r=RustEngine.query(["op":"touchedWord","before":before ?? "","after":after ?? ""]) as? [String:Any] else { return nil }
        self.before=r["before"] as! String; self.after=r["after"] as! String; editable=r["editable"] as! Bool
    }
}
