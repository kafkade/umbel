import SwiftUI

/// "Choose a day…" for a snooze (spec D4): a calendar from tomorrow on.
struct SnoozeDaySheet: View {
    let plantName: String
    let today: String
    let choose: (String) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var day = Date()

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: Metrics.md) {
                Text("The \(plantName) comes back to Today that morning.")
                    .foregroundStyle(Palette.inkSecondary)
                DatePicker("Snooze until", selection: $day, in: tomorrow..., displayedComponents: .date)
                    .datePickerStyle(.graphical)
                    .tint(Palette.leafStroke)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, Metrics.md)
            .padding(.top, Metrics.md)
            .background(Palette.ground)
            .navigationTitle("Snooze until")
            .navigationBarTitleDisplayModeInline()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Snooze") {
                        choose(Day.string(day))
                        dismiss()
                    }
                }
            }
        }
        .presentationDetents([.large])
        .onAppear { day = tomorrow }
    }

    private var tomorrow: Date {
        Day.parse(Day.adding(1, to: today) ?? today) ?? Date()
    }
}
