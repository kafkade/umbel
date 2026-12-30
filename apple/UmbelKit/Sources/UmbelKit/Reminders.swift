import Foundation

/// Reminder days and their delivery record (research R7).
extension UmbelKit {
    /// Each day from `from` (`YYYY-MM-DD`) for `days` days with anything due, and how many
    /// plants.
    public func reminders(from: String, days: UInt32) throws(UmbelKitError) -> [Reminder] {
        let now = clockNow()
        return try call { try $0.reminders(from: from, days: days, now: now) }
    }

    public func reminderRecord() throws(UmbelKitError) -> ReminderRecord {
        try call { try $0.reminderRecord() }
    }

    public func setReminderRecord(_ record: ReminderRecord) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.setReminderRecord(record: record, now: now) }
    }
}
