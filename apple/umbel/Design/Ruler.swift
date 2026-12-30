import SwiftUI

/// What the ruler draws (contracts/core-api.md `RhythmMark`).
struct RulerMark: Equatable, Sendable {
    /// Days since the last watering; `nil` before the first.
    var daysSinceWatering: Int?
    /// The window in which the soil is expected to be dry enough, in days since watering.
    var windowFrom: Int
    var windowTo: Int
    /// The window is the library's first guess, not learned yet.
    var firstGuess: Bool
    /// A symptom was noticed in this cycle.
    var symptom: Bool
}

/// The signature component (DESIGN.md "The ruler"): day ticks, one ink stroke from the last
/// watering to now, the check window under it (dashed for a first guess), an ember dot for a
/// symptom, and the interval as a spec numeral. Hidden from VoiceOver: the row says it in
/// words.
struct Ruler: View {
    let mark: RulerMark
    var width: CGFloat = 92

    var body: some View {
        VStack(alignment: .trailing, spacing: 2) {
            Text(numeral)
                .displayFont(.spec)
                .foregroundStyle(Palette.ink)
            Canvas { context, size in draw(in: &context, size: size) }
                .frame(width: width, height: 20)
        }
        .accessibilityHidden(true)
    }

    private var numeral: String {
        mark.daysSinceWatering.map { "\($0) d" } ?? "–"
    }

    private func draw(in context: inout GraphicsContext, size: CGSize) {
        let since = mark.daysSinceWatering ?? 0
        let span = CGFloat(max(mark.windowTo + 2, since + 1, 8))
        let x = { (day: Int) in 1 + (size.width - 2) * CGFloat(day) / span }
        let baseline: CGFloat = 12

        var ticks = Path()
        ticks.move(to: CGPoint(x: 1, y: baseline))
        ticks.addLine(to: CGPoint(x: size.width - 1, y: baseline))
        for day in 0...Int(span) {
            ticks.move(to: CGPoint(x: x(day), y: day % 5 == 0 ? 5 : 8))
            ticks.addLine(to: CGPoint(x: x(day), y: baseline))
        }
        context.stroke(ticks, with: .color(Palette.inkSecondary), lineWidth: 0.7)

        var window = Path()
        window.move(to: CGPoint(x: x(mark.windowFrom), y: 17))
        window.addLine(to: CGPoint(x: x(mark.windowTo), y: 17))
        context.stroke(window, with: .color(Palette.leafStroke),
                       style: StrokeStyle(lineWidth: 3, dash: mark.firstGuess ? [3, 2] : []))

        if mark.daysSinceWatering != nil {
            var stroke = Path()
            stroke.move(to: CGPoint(x: 1, y: baseline))
            stroke.addLine(to: CGPoint(x: x(since), y: baseline))
            context.stroke(stroke, with: .color(Palette.ink), style: StrokeStyle(lineWidth: 2.6, lineCap: .butt))
        }
        if mark.symptom {
            let dot = CGRect(x: x(since) - 3.2, y: baseline - 3.2, width: 6.4, height: 6.4)
            context.fill(Path(ellipseIn: dot), with: .color(Palette.ember))
        }
    }
}

#Preview("Ruler") {
    VStack(alignment: .trailing, spacing: 24) {
        Ruler(mark: RulerMark(daysSinceWatering: 6, windowFrom: 5, windowTo: 7, firstGuess: false, symptom: false))
        Ruler(mark: RulerMark(daysSinceWatering: 4, windowFrom: 3, windowTo: 5, firstGuess: true, symptom: false))
        Ruler(mark: RulerMark(daysSinceWatering: 2, windowFrom: 4, windowTo: 6, firstGuess: false, symptom: true))
        Ruler(mark: RulerMark(daysSinceWatering: nil, windowFrom: 3, windowTo: 5, firstGuess: true, symptom: false))
    }
    .padding()
    .background(Palette.ground)
}
