package moop.phone.ui

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.util.AttributeSet
import android.view.View
import android.view.animation.PathInterpolator
import moop.phone.R

/** "Moop" unfolding into "Mobile desktop": Mo + bile deskt + op. */
class OpeningView(context: Context, attributes: AttributeSet?) : View(context, attributes) {
    private val ends = paint(context.getColor(R.color.text))
    private val fold = paint(context.getColor(R.color.muted))
    private var progress = 0f

    init {
        contentDescription = context.getString(R.string.opening_description)
    }

    fun play(onFinished: () -> Unit) {
        ValueAnimator.ofFloat(0f, 1f).apply {
            startDelay = 260
            duration = 520
            interpolator = PathInterpolator(0.3f, 0.9f, 0.25f, 1f)
            addUpdateListener {
                progress = it.animatedValue as Float
                invalidate()
            }
            start()
        }
        animate().alpha(0f).setStartDelay(1080).setDuration(160).withEndAction(onFinished).start()
    }

    override fun onDraw(canvas: Canvas) {
        val left = ends.measureText(LEFT)
        val open = fold.measureText(MIDDLE) * progress
        val start = (width - left - open - ends.measureText(RIGHT)) / 2
        val baseline = height / 2f - (ends.ascent() + ends.descent()) / 2

        canvas.drawText(LEFT, start, baseline, ends)
        canvas.save()
        canvas.clipRect(start + left, 0f, start + left + open, height.toFloat())
        canvas.drawText(MIDDLE, start + left, baseline, fold)
        canvas.restore()
        canvas.drawText(RIGHT, start + left + open, baseline, ends)
    }

    private fun paint(textColor: Int) = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = textColor
        textSize = 40 * resources.displayMetrics.scaledDensity
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        letterSpacing = -0.03f
    }

    private companion object {
        const val LEFT = "Mo"
        const val MIDDLE = "bile deskt"
        const val RIGHT = "op"
    }
}
