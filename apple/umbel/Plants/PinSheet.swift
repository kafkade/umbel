import SwiftUI
import UmbelKit

/// Pin a schedule (spec FR-018; mockup "Pin a schedule"): every so many days from the last
/// watering. umbel stops learning until it's unpinned.
struct PinSheet: View {
    @Environment(\.dismiss) private var dismiss
    let plan: PlanInfo
    let schedule: Schedule?
    let lastWatered: String?
    let today: String
    let pin: (UInt32) -> Void
    @State private var days = 7

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: Metrics.md) {
                Text("A pinned schedule never changes. umbel stops learning this plant's rhythm until you unpin it.")
                    .foregroundStyle(Palette.inkSecondary)
                    .fixedSize(horizontal: false, vertical: true)
                HStack(alignment: .firstTextBaseline) {
                    Text("\(days)").displayFont(.plantName).foregroundStyle(Palette.ink)
                    Text(days == 1 ? "day" : "days").foregroundStyle(Palette.inkSecondary)
                    Spacer()
                    Stepper("Every \(days) days", value: $days, in: 1 ... 365)
                        .labelsHidden()
                }
                .accessibilityElement(children: .combine)
                VStack(spacing: 0) {
                    line("Counting from", counting)
                    line("Next check", next)
                }
                Spacer(minLength: 0)
            }
            .padding(.horizontal, Metrics.md)
            .padding(.top, Metrics.md)
            .background(Palette.ground)
            .navigationTitle("Pin a schedule")
            .navigationBarTitleDisplayModeInline()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Pin") {
                        pin(UInt32(days))
                        dismiss()
                    }
                }
            }
        }
        .presentationDetents([.medium, .large])
        .presentationBackground(Palette.ground)
        .onAppear {
            days = Int(plan.pinnedDays ?? UInt32(max(1, (schedule?.rhythmDays ?? 7).rounded())))
        }
    }

    private func line(_ title: LocalizedStringKey, _ value: String) -> some View {
        VStack(spacing: 0) {
            HStack {
                Text(title).foregroundStyle(Palette.ink)
                Spacer()
                Text(value).foregroundStyle(Palette.inkSecondary).multilineTextAlignment(.trailing)
            }
            .frame(minHeight: 48)
            Rectangle().fill(Palette.rule).frame(height: 1)
        }
        .accessibilityElement(children: .combine)
    }

    private var anchor: String { lastWatered ?? today }

    private var counting: String {
        guard let lastWatered else { return String(localized: "Today") }
        return String(localized: "Last watered, \(Day.spoken(lastWatered, from: today))")
    }

    private var next: String {
        let day = Day.adding(days, to: anchor) ?? today
        let shown = max(day, today)
        return Day.parse(shown)?.formatted(.dateTime.weekday(.wide).day().month(.wide)) ?? shown
    }
}
