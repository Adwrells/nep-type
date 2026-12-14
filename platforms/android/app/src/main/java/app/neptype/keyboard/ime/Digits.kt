package app.neptype.keyboard.ime

/** Map one keyboard key, never existing editor text or a pasted string. */
internal fun digitForKey(value: String, devanagari: Boolean): String {
    val digit = value.singleOrNull() ?: return value
    return if (devanagari && digit in '0'..'9') ('०' + (digit - '0')).toString() else value
}
