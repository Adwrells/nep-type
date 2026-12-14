package app.neptype.keyboard.ime

import org.junit.Assert.assertEquals
import org.junit.Test

class DigitsTest {
    @Test fun mapsAllTenDigitsOnlyWhenEnabled() {
        for ((ascii, nepali) in "0123456789".zip("०१२३४५६७८९")) {
            assertEquals(nepali.toString(), digitForKey(ascii.toString(), true))
            assertEquals(ascii.toString(), digitForKey(ascii.toString(), false))
        }
    }

    @Test fun leavesOtherKeysUntouched() {
        for (value in listOf("", ".", ":", "-", "a", "३", "123", "3.5")) {
            assertEquals(value, digitForKey(value, true))
        }
    }
}
