package app.neptype.keyboard.ime

import kotlin.math.abs

/**
 * Turns a finger on Space into cursor steps: letters sideways, lines up and down.
 * The same rules as the iPhone keyboard (SpaceCursor.swift), in dp.
 */
class CursorDrag(private var x: Float, private var y: Float) {
    var letters = 0
        private set
    var lines = 0
        private set

    /**
     * Sets [letters] and [lines] to the steps since the last call. Only the direction the finger
     * mostly moved in counts, so a sideways slide that drifts a little never changes line.
     */
    fun move(toX: Float, toY: Float) {
        val dx = toX - x
        val dy = toY - y
        letters = 0
        lines = 0
        if (abs(dy) > abs(dx)) {
            lines = (dy / LINE_STEP).toInt()
            if (lines != 0) { x = toX; y += lines * LINE_STEP }
        } else {
            letters = (dx / LETTER_STEP).toInt()
            if (letters != 0) { x += letters * LETTER_STEP; y = toY }
        }
    }

    companion object {
        const val LETTER_STEP = 9f
        const val LINE_STEP = 26f
        /** How far a finger slides on Space before it moves the cursor without a hold; a tap that rolls stays a space. */
        const val SLIDE_START = 20f

        fun startsSliding(dx: Float, dy: Float) = abs(dx) >= SLIDE_START && abs(dx) > abs(dy)
    }
}
