import Charts
import SwiftUI
import UmbelKit

/// The drying rhythm (docs/design/README.md "The drying rhythm"): a sketch of your checks,
/// not a measurement. Each watering is a filled mark at the top, a "still damp" check a
/// hollow mark on the way down, and the bar below is when umbel expected the soil to be
/// dry enough (dashed for a first guess). VoiceOver reads a plain summary instead.
struct RhythmChart: View {
    let chart: DryingChart

    var body: some View {
        VStack(alignment: .leading, spacing: Metrics.sm) {
            Chart {
                // Each window as a dark-leaf bar under the strokes, dashed for a first guess,
                // as on the ruler.
                ForEach(Array(chart.windows.enumerated()), id: \.offset) { _, window in
                    if let from = Day.parse(window.from), let to = Day.parse(window.to) {
                        RuleMark(xStart: .value("From", from.addingTimeInterval(-43_200)),
                                 xEnd: .value("To", to.addingTimeInterval(43_200)),
                                 y: .value("Window", -0.08))
                            .foregroundStyle(Palette.leafStroke)
                            .lineStyle(StrokeStyle(lineWidth: 4, dash: window.firstGuess ? [4, 3] : []))
                    }
                }
                ForEach(Array(strokes.enumerated()), id: \.offset) { index, stroke in
                    ForEach(stroke, id: \.date) { point in
                        LineMark(x: .value("Day", point.date), y: .value("Moisture", point.level),
                                 series: .value("Cycle", index))
                            .foregroundStyle(Palette.ink)
                            .lineStyle(StrokeStyle(lineWidth: 1.4))
                    }
                }
                ForEach(chart.waterings, id: \.self) { day in
                    if let date = Day.parse(day) {
                        PointMark(x: .value("Watered", date), y: .value("Moisture", 1))
                            .symbol(.circle)
                            .symbolSize(44)
                            .foregroundStyle(Palette.ink)
                    }
                }
                ForEach(Array(chart.checks.enumerated()), id: \.offset) { _, check in
                    if check.soil != .dryEnough, let date = Day.parse(check.on) {
                        PointMark(x: .value("Checked", date), y: .value("Moisture", level(check)))
                            .symbol {
                                Circle().strokeBorder(Palette.ink, lineWidth: 1.4)
                                    .background(Circle().fill(Palette.ground))
                                    .frame(width: 8, height: 8)
                            }
                    }
                    if check.symptom, let date = Day.parse(check.on) {
                        PointMark(x: .value("Symptom", date), y: .value("Moisture", level(check)))
                            .symbolSize(18)
                            .foregroundStyle(Palette.ember)
                    }
                }
                if let today = Day.parse(chart.today) {
                    RuleMark(x: .value("Today", today))
                        .foregroundStyle(Palette.ink)
                        .lineStyle(StrokeStyle(lineWidth: 1))
                }
            }
            .chartYScale(domain: -0.15 ... 1.1)
            .chartYAxis(.hidden)
            .chartXScale(domain: domain)
            .chartXAxis {
                AxisMarks(values: .stride(by: .day, count: 7)) { _ in
                    AxisTick(stroke: StrokeStyle(lineWidth: 0.7)).foregroundStyle(Palette.inkSecondary)
                    AxisValueLabel(format: .dateTime.day().month(.abbreviated))
                        .foregroundStyle(Palette.inkSecondary)
                }
            }
            .frame(height: 150)
            .accessibilityRepresentation {
                Text("Drying rhythm").accessibilityValue(summary)
            }
            Text("Filled: watered. Hollow: still damp. The bar below: when umbel expects the soil to be dry enough, dashed for a first guess. A sketch of your checks, not a measurement.")
                .font(.footnote)
                .foregroundStyle(Palette.inkSecondary)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private var domain: ClosedRange<Date> {
        let from = Day.parse(chart.from) ?? Date()
        let today = Day.parse(chart.today) ?? Date()
        let end = chart.windows.compactMap { Day.parse($0.to) }.max().map { max($0, today) } ?? today
        return from ... end.addingTimeInterval(2 * 86_400)
    }

    private func level(_ check: DryingCheck) -> Double {
        check.soil == .stillDamp ? 0.35 : 0.6
    }

    /// One stroke a cycle, from the watering down through its checks.
    private var strokes: [[(date: Date, level: Double)]] {
        let waterings = chart.waterings.compactMap(Day.parse)
        return waterings.enumerated().map { index, watered in
            let end = index + 1 < waterings.count ? waterings[index + 1] : .distantFuture
            var points = [(date: watered, level: 1.0)]
            // Down through its checks to the "dry enough" that led to the next watering.
            for check in chart.checks {
                guard let date = Day.parse(check.on), date > watered, date <= end else { continue }
                if date == end, check.soil != .dryEnough { continue }
                points.append((date: date, level: check.soil == .dryEnough ? 0.0 : level(check)))
            }
            return points
        }
    }

    /// "Watered 3 times in 6 weeks, last on Monday; 2 checks found it still damp."
    private var summary: String {
        let damp = chart.checks.filter { $0.soil == .stillDamp }.count
        let last = chart.waterings.last.map { Day.spoken($0, from: chart.today) }
        var text = String(localized: "Watered \(chart.waterings.count) times in 6 weeks")
        if let last { text += String(localized: ", last on \(last)") }
        if damp > 0 { text += String(localized: "; \(damp) checks found it still damp") }
        return text + "."
    }
}
