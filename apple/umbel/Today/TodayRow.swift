import SwiftUI
import UmbelKit

/// One plant on Today (DESIGN.md "Layout"): a 48-pt photo, name and room, the reason led by
/// its state mark, and the ruler. At accessibility sizes the ruler moves under the text.
/// VoiceOver reads it as one element, with the actions as custom actions.
struct TodayRowView: View {
    let row: TodayRow
    let today: String
    let open: () -> Void
    let checkIn: () -> Void
    let snooze: () -> Void
    let skip: () -> Void
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    var body: some View {
        Button(action: open) {
            layout
                .frame(minHeight: Metrics.rowMinHeight)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(spoken)
        .accessibilityHint("Opens the plant")
        .accessibilityAction(named: Text(checkInTitle), checkIn)
        .accessibilityAction(named: "Snooze", snooze)
        .accessibilityAction(named: "Skip", skip)
        .swipeActions(edge: .leading, allowsFullSwipe: true) {
            Button(checkInTitle, systemImage: watering ? "drop" : "checkmark", action: checkIn)
                .tint(Palette.leafStroke)
        }
        .swipeActions(edge: .trailing, allowsFullSwipe: false) {
            Button("Skip", systemImage: "forward", action: skip)
                .tint(Palette.inkSecondary)
            Button("Snooze", systemImage: "moon.zzz", action: snooze)
                .tint(Palette.leafStroke)
        }
        .contextMenu {
            Button(checkInTitle, systemImage: watering ? "drop" : "checkmark", action: checkIn)
            Button("Snooze", systemImage: "moon.zzz", action: snooze)
            Button("Skip", systemImage: "forward", action: skip)
        }
    }

    @ViewBuilder private var layout: some View {
        if dynamicTypeSize.isAccessibilitySize {
            HStack(alignment: .top, spacing: Metrics.md) {
                photo
                VStack(alignment: .leading, spacing: Metrics.sm) {
                    words
                    if watering { Ruler(mark: rulerMark, width: 140) }
                }
            }
        } else {
            HStack(alignment: .top, spacing: Metrics.md) {
                photo
                words.frame(maxWidth: .infinity, alignment: .leading)
                if watering { Ruler(mark: rulerMark) }
            }
        }
    }

    private var photo: some View {
        PlantPhoto(photoId: row.plant.coverPhotoId)
            .frame(width: Metrics.rowPhoto, height: Metrics.rowPhoto)
    }

    private var words: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text("\(Text(row.plant.name).font(.headline).foregroundStyle(done ? Palette.inkSecondary : Palette.ink))\(Text(" · \(row.plant.place)").font(.subheadline).foregroundStyle(Palette.inkSecondary))")
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                StateMark(state: state)
                Text(reason)
                    .font(.subheadline)
                    .foregroundStyle(Palette.inkSecondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    private var done: Bool { row.section == .doneToday }

    private var watering: Bool { row.task == .water }

    private var checkInTitle: String {
        watering ? String(localized: "Check in") : String(localized: "Mark done")
    }

    private var reason: String { ReasonText.row(row.task, row.reason, today: today) }

    private var state: StateMark.State {
        if done { return .done }
        if case .checkSooner = row.reason { return .symptom }
        if row.mark.symptom != nil { return .symptom }
        if row.mark.firstGuess { return .firstGuess }
        return .due
    }

    private var rulerMark: RulerMark {
        RulerMark(daysSinceWatering: row.mark.daysSinceWatering.map(Int.init),
                  windowFrom: Int(row.mark.windowFrom), windowTo: Int(row.mark.windowTo),
                  firstGuess: row.mark.firstGuess, symptom: row.mark.symptom != nil)
    }

    /// "Monstera, Living room. Check soil: watered 6 days ago. Usual check window 5 to 7 days."
    private var spoken: String {
        var parts = ["\(row.plant.name), \(row.plant.place)", reason]
        if watering, row.mark.daysSinceWatering != nil {
            parts.append(String(localized: "Usual check window \(Int(row.mark.windowFrom)) to \(Int(row.mark.windowTo)) days after watering"))
        }
        return parts.joined(separator: ". ")
    }
}

/// The shape that leads a reason, so state is never colour alone: a ring when due, a dashed
/// ring for a first guess, an ember dot for a symptom, a check mark when done.
struct StateMark: View {
    enum State { case due, firstGuess, symptom, done }
    let state: State
    @ScaledMetric(relativeTo: .subheadline) private var size: CGFloat = 11

    var body: some View {
        Group {
            switch state {
            case .due:
                Circle().stroke(Palette.inkSecondary, lineWidth: 1.4)
            case .firstGuess:
                Circle().stroke(Palette.inkSecondary, style: StrokeStyle(lineWidth: 1.4, dash: [2, 2]))
            case .symptom:
                Circle().fill(Palette.ember)
            case .done:
                Image(systemName: "checkmark")
                    .font(.system(size: size, weight: .bold))
                    .foregroundStyle(Palette.ink)
            }
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}
