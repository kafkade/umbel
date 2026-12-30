import Foundation
import UmbelKit
import UserNotifications

/// What the scheduler reads and records: UmbelKit in the app, a fake in tests.
protocol ReminderSource: Sendable {
    func settings() async throws -> Settings
    func reminders(from: String, days: UInt32) async throws -> [Reminder]
    func reminderRecord() async throws -> ReminderRecord
    func setReminderRecord(_ record: ReminderRecord) async throws
}

extension UmbelKit: ReminderSource {}

/// The parts of the notification center the scheduler uses, so tests can stand in for it.
protocol ReminderCenter: Sendable {
    func pendingIDs() async -> [String]
    func add(id: String, at components: DateComponents, body: String) async throws
    func remove(ids: [String]) async
}

/// The daily reminder (research R7; spec FR-031, FR-032): one request for each day with
/// anything due over the next 28 days, at the chosen time, saying how many plants and never
/// which. The set is rebuilt at launch, after every change, and when the time zone or the
/// time changes. Its record makes sure a reminder that fired never comes again that day.
actor ReminderScheduler {
    static let horizon: UInt32 = 28
    static let prefix = "umbel.reminder."

    private let source: any ReminderSource
    private let center: any ReminderCenter
    private let clock: @Sendable () -> Date
    private let timeZone: @Sendable () -> TimeZone

    init(source: any ReminderSource, center: any ReminderCenter,
         clock: @escaping @Sendable () -> Date = { Date() },
         timeZone: @escaping @Sendable () -> TimeZone = { .current }) {
        self.source = source
        self.center = center
        self.clock = clock
        self.timeZone = timeZone
    }

    /// The rebuild in progress, so the next one waits for it: an actor is reentrant at each
    /// `await`, and two rebuilds interleaved would undo each other's requests.
    private var running: Task<Void, Error>?

    /// Replaces the pending set. Safe to call at any time; calls run one after another.
    func rebuild() async throws {
        let previous = running
        let task = Task {
            _ = try? await previous?.value
            try await self.replace()
        }
        running = task
        try await task.value
    }

    private func replace() async throws {
        let now = clock()
        let settings = try await source.settings()
        var record = try await source.reminderRecord()

        // Which of the last set has fired: a scheduled request whose time has passed did;
        // a planned one (a rebuild interrupted before iOS took them all) did unless it's still
        // pending. Delivered or unknown, it counts as fired: at worst one missed reminder,
        // never a second (research R7).
        let pending = Set(await center.pendingIDs())
        var reminded = record.remindedOn
        for request in record.requests {
            guard let fires = date(request.on, request.time), fires <= now else { continue }
            let fired = request.scheduled || !pending.contains(Self.prefix + request.on)
            if fired, request.on > (reminded ?? "") { reminded = request.on }
        }

        await center.remove(ids: Array(pending.filter { $0.hasPrefix(Self.prefix) }))
        guard settings.remindersOn else {
            try await source.setReminderRecord(ReminderRecord(requests: [], remindedOn: reminded))
            return
        }

        let today = day(now)
        let time = settings.reminderTime
        let days = try await source.reminders(from: today, days: Self.horizon).filter { reminder in
            guard reminder.on > (reminded ?? "") else { return false }
            guard let fires = date(reminder.on, time) else { return false }
            return fires > now
        }

        // Planned first, then scheduled once iOS has taken every request.
        record = ReminderRecord(requests: days.map { ReminderRequest(on: $0.on, time: time, scheduled: false) },
                                remindedOn: reminded)
        try await source.setReminderRecord(record)
        for reminder in days {
            guard let components = components(reminder.on, time) else { continue }
            try await center.add(id: Self.prefix + reminder.on, at: components, body: Self.body(reminder.plants))
        }
        record.requests = record.requests.map { ReminderRequest(on: $0.on, time: $0.time, scheduled: true) }
        try await source.setReminderRecord(record)
    }

    /// "3 plants to check": a count, never names (spec FR-035).
    static func body(_ plants: UInt32) -> String {
        plants == 1 ? String(localized: "1 plant to check") : String(localized: "\(Int(plants)) plants to check")
    }

    private var calendar: Calendar {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = timeZone()
        return calendar
    }

    private func day(_ date: Date) -> String {
        let c = calendar.dateComponents([.year, .month, .day], from: date)
        return String(format: "%04d-%02d-%02d", c.year ?? 0, c.month ?? 0, c.day ?? 0)
    }

    private func components(_ day: String, _ time: String) -> DateComponents? {
        let d = day.split(separator: "-").compactMap { Int($0) }
        let t = time.split(separator: ":").compactMap { Int($0) }
        guard d.count == 3, t.count == 2 else { return nil }
        var c = DateComponents(year: d[0], month: d[1], day: d[2], hour: t[0], minute: t[1])
        c.timeZone = timeZone()
        return c
    }

    private func date(_ day: String, _ time: String) -> Date? {
        components(day, time).flatMap { calendar.date(from: $0) }
    }
}

/// The system's notification center.
struct SystemReminderCenter: ReminderCenter {
    func pendingIDs() async -> [String] {
        await UNUserNotificationCenter.current().pendingNotificationRequests().map(\.identifier)
    }

    func add(id: String, at components: DateComponents, body: String) async throws {
        let content = UNMutableNotificationContent()
        content.title = "umbel"
        content.body = body
        let trigger = UNCalendarNotificationTrigger(dateMatching: components, repeats: false)
        try await UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: id, content: content, trigger: trigger))
    }

    func remove(ids: [String]) async {
        UNUserNotificationCenter.current().removePendingNotificationRequests(withIdentifiers: ids)
    }

    /// Asks for permission; only when reminders are turned on (FR-031).
    static func authorize() async -> Bool {
        (try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])) ?? false
    }
}
