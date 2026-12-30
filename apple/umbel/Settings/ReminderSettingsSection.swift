import SwiftUI
import UmbelKit

/// The daily reminder (as chosen in T028; spec FR-031, FR-032): off by default; turned on,
/// it asks permission, then reminds at the chosen time, 9:00 unless changed.
struct ReminderSettingsSection: View {
    @Environment(AppModel.self) private var model
    @State private var refused = false
    /// The time as shown, while its saves catch up.
    @State private var chosen: Date?

    var body: some View {
        RuledBlock(title: "Reminder") {
            Toggle("Daily reminder", isOn: onBinding)
                .tint(Palette.leafFill)
                .foregroundStyle(Palette.ink)
                .padding(.vertical, 4)
            if model.settings?.remindersOn == true {
                Divider().overlay(Palette.rule)
                DatePicker("Time", selection: timeBinding, displayedComponents: .hourAndMinute)
                    .foregroundStyle(Palette.ink)
                    .tint(Palette.leafStroke)
                    .padding(.vertical, 4)
            }
            Divider().overlay(Palette.rule)
            Text(refused
                 ? "Notifications are off for umbel. Turn them on in the Settings app to get a daily reminder."
                 : "At most one a day, only when something needs a check. It says how many plants, never their names.")
                .font(.footnote)
                .foregroundStyle(Palette.inkSecondary)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private var time: String { model.settings?.reminderTime ?? "09:00" }

    private var onBinding: Binding<Bool> {
        Binding(get: { model.settings?.remindersOn ?? false }, set: { on in
            Task {
                let isOn = await model.setReminders(on: on, time: time)
                refused = on && !isOn
            }
        })
    }

    private var timeBinding: Binding<Date> {
        Binding(get: {
            if let chosen { return chosen }
            let parts = time.split(separator: ":").compactMap { Int($0) }
            return Calendar.current.date(bySettingHour: parts.first ?? 9, minute: parts.last ?? 0, second: 0, of: Date()) ?? Date()
        }, set: { date in
            chosen = date
            let c = Calendar.current.dateComponents([.hour, .minute], from: date)
            Task { await model.setReminders(on: true, time: String(format: "%02d:%02d", c.hour ?? 9, c.minute ?? 0)) }
        })
    }
}
