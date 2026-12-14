package app.neptype.keyboard.ime

import android.text.InputType
import java.io.File
import java.util.Base64
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Keyboard logic that runs without a device. Gradle runs unit tests from the app module folder. */
class KeyboardLogicTest {
    private val model = File("src/main/res/raw/key_letter_model.bin").readBytes()

    @Test
    fun keyModelMatchesTheIphoneKeyboard() {
        val swift = File("../../ios/NepTypeKeyboard/KeyLetterModel.swift").readText()
        val encoded = swift.substringAfter("base64Encoded: \"\"\"").substringBefore("\"\"\"")
        val iphone = Base64.getMimeDecoder().decode(encoded.filterNot { it.isWhitespace() })
        assertEquals(KeyLetterModel.SIZE, model.size)
        assertArrayEquals(iphone, model)
    }

    @Test
    fun keyModelPrefersLikelyLetters() {
        val letters = KeyLetterModel(model)
        // After "ch", "h" (chh) and "a" are far likelier than "q" in Roman Nepali.
        assertTrue(letters.bits('a', "ch") < letters.bits('q', "ch"))
        assertTrue(letters.bits('h', "c") < letters.bits('x', "c"))
        assertEquals(0.0, letters.bits('1', "ab"), 0.0)
    }

    @Test
    fun passwordsEmailsAndLinksTypeLetters() {
        val text = InputType.TYPE_CLASS_TEXT
        for (variation in listOf(
            InputType.TYPE_TEXT_VARIATION_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
            InputType.TYPE_TEXT_VARIATION_URI,
            InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
        )) assertTrue(NepTypeInputMethodService.requiresLiteralInput(text or variation))
        assertTrue(NepTypeInputMethodService.requiresLiteralInput(InputType.TYPE_NULL))
        assertTrue(NepTypeInputMethodService.requiresLiteralInput(InputType.TYPE_CLASS_NUMBER))
        assertTrue(NepTypeInputMethodService.requiresLiteralInput(InputType.TYPE_CLASS_PHONE))
    }

    @Test
    fun messagesConvert() {
        val text = InputType.TYPE_CLASS_TEXT
        assertFalse(NepTypeInputMethodService.requiresLiteralInput(text))
        assertFalse(NepTypeInputMethodService.requiresLiteralInput(text or InputType.TYPE_TEXT_VARIATION_SHORT_MESSAGE))
        assertFalse(NepTypeInputMethodService.requiresLiteralInput(text or InputType.TYPE_TEXT_FLAG_MULTI_LINE))
    }

    @Test
    fun wordAtCaretFindsWholeWords() {
        val nepali = WordAtCaret.find("म ठी", "क छु")!!
        assertEquals("ठीक", nepali.text)
        assertFalse(nepali.isRoman)
        assertEquals("janchu", WordAtCaret.find("ma jan", "chu.")!!.text)
        assertNull(WordAtCaret.find("ma ", " ho"))
        assertNull(WordAtCaret.find("abcठी", ""))
        assertNull(WordAtCaret.find("छ।", ""))
    }

    @Test
    fun romanizeGivesALookupSpelling() {
        assertEquals("namaste", WordAtCaret.romanize("नमस्ते"))
        assertEquals("thik", WordAtCaret.romanize("ठीक"))
        assertEquals("chh", WordAtCaret.romanize("छ"))
    }

    private fun CursorDrag.steps(x: Float, y: Float): Pair<Int, Int> { move(x, y); return letters to lines }

    @Test
    fun slidingOnSpaceMovesLettersAndLines() {
        val drag = CursorDrag(100f, 100f)
        assertEquals(0 to 0, drag.steps(108f, 100f))
        assertEquals(2 to 0, drag.steps(119f, 104f))
        assertEquals(-3 to 0, drag.steps(90f, 100f))
        assertEquals(0 to -1, drag.steps(91f, 70f))
        assertEquals(0 to 2, drag.steps(91f, 130f))
    }

    @Test
    fun sidewaysDriftNeverChangesLine() {
        val drag = CursorDrag(0f, 0f)
        for (i in 1..100) assertEquals(0, drag.steps(i * 3f, i * 1f).second)
    }

    @Test
    fun aSpaceTapThatRollsStaysASpace() {
        assertFalse(CursorDrag.startsSliding(12f, 3f))
        assertFalse(CursorDrag.startsSliding(22f, -40f))
        assertTrue(CursorDrag.startsSliding(-21f, 5f))
    }
}
