import Foundation
import Testing
import UmbelKit
@testable import umbel

/// The reminder's rules with a fake notification center (tasks T076; research R7): one
/// request per due day, counts and never names, and a reminder that fired never comes back
/// the same day.
@Suite(.serialized)
struct ReminderSchedulerTests {
    /// Days due from the scheduler's `from`, and the record it keeps.
    actor Source: ReminderSource {
        var on = true
        var time = "09:00"
        var due: [String: UInt32] = [:]
        var record = ReminderRecord(requests: [], remindedOn: nil)
        var failRecordAfterPlanned = false

        func settings() async throws -> Settings { Settings(hemisphere: .north, remindersOn: on, reminderTime: time, firstRunFinished: true) }
        func reminders(from: String, days: UInt32) async throws -> [Reminder] {
            let calendar = Calendar(identifier: .gregorian)
            let start = Clock.date(from + "T12:00:00Z")
            let end = calendar.date(byAdding: .day, value: Int(days), to: start)!
            let last = ISO8601DateFormatter.string(from: end, timeZone: .gmt, formatOptions: [.withFullDate])
            return due.filter { $0.key >= from && $0.key < last }.sorted { $0.key < $1.key }
                .map { Reminder(on: $0.key, plants: $0.value) }
        }
        func reminderRecord() async throws -> ReminderRecord { record }
        func setReminderRecord(_ record: ReminderRecord) async throws {
            if failRecordAfterPlanned, record.requests.contains(where: \.scheduled) {
                throw UmbelKitError.notOpen
            }
            self.record = record
        }
        func set(on: Bool? = nil, time: String? = nil, due: [String: UInt32]? = nil, fail: Bool? = nil) {
            if let on { self.on = on }
            if let time { self.time = time }
            if let due { self.due = due }
            if let fail { failRecordAfterPlanned = fail }
        }
    }

    /// Pending requests by id; `deliver(through:)` fires those due by then, as iOS would.
    actor Center: ReminderCenter {
        var pending: [String: (DateComponents, String)] = [:]
        var delivered: [String] = []

        func pendingIDs() async -> [String] { Array(pending.keys) }
        func add(id: String, at components: DateComponents, body: String) async throws { pending[id] = (components, body) }
        func remove(ids: [String]) async { ids.forEach { pending[$0] = nil } }

        func deliver(through date: Date) {
            for (id, (components, _)) in pending {
                guard let when = Calendar(identifier: .gregorian).date(from: components), when <= date else { continue }
                pending[id] = nil
                delivered.append(id)
            }
        }
        func bodies() -> [String] { pending.values.map(\.1) }
        func ids() -> [String] { pending.keys.sorted() }
    }

    final class Clock: @unchecked Sendable {
        var now: Date
        init(_ text: String) { now = Clock.date(text) }
        static func date(_ text: String) -> Date {
            let formatter = ISO8601DateFormatter()
            formatter.timeZone = TimeZone(identifier: "Europe/London")
            return formatter.date(from: text)!
        }
        func set(_ text: String) { now = Clock.date(text) }
    }

    let source = Source()
    let center = Center()
    let clock = Clock("2027-01-10T08:00:00Z")

    var scheduler: ReminderScheduler {
        ReminderScheduler(source: source, center: center, clock: { [clock] in clock.now },
                          timeZone: { TimeZone(identifier: "Europe/London")! })
    }

    func days(_ from: Int, _ count: Int, plants: UInt32 = 2) -> [String: UInt32] {
        var out: [String: UInt32] = [:]
        for n in 0..<count { out[String(format: "2027-01-%02d", from + n)] = plants }
        return out
    }

    @Test func onePerDueDayWithCountsAndNoNames() async throws {
        await source.set(due: days(10, 20).merging(["2027-02-20": 1]) { a, _ in a })
        try await scheduler.rebuild()
        let ids = await center.ids()
        #expect(ids.count == 20, "within 28 days")
        #expect(ids.first == "umbel.reminder.2027-01-10")
        let bodies = await center.bodies()
        #expect(bodies.allSatisfy { $0 == "2 plants to check" })
        let record = await source.record
        #expect(record.requests.allSatisfy { $0.scheduled })
    }

    @Test func dueTodayBeforeTheTimeGetsTodaysReminder() async throws {
        try await scheduler.rebuild()
        #expect(await center.ids().isEmpty)
        await source.set(due: ["2027-01-10": 1])
        try await scheduler.rebuild()
        #expect(await center.ids() == ["umbel.reminder.2027-01-10"])
        #expect(await center.bodies() == ["1 plant to check"])
    }

    @Test func afterOneFiredNoSecondThatDay() async throws {
        await source.set(due: days(10, 3))
        try await scheduler.rebuild()
        // It fires at 9:00 with the app closed; the person reopens at 10:00 and moves the
        // time to 18:00, then turns reminders off and on.
        clock.set("2027-01-10T10:00:00Z")
        await center.deliver(through: clock.now)
        try await scheduler.rebuild()
        #expect(await source.record.remindedOn == "2027-01-10")
        await source.set(time: "18:00")
        try await scheduler.rebuild()
        await source.set(on: false)
        try await scheduler.rebuild()
        #expect(await center.ids().isEmpty, "off removes every pending request")
        await source.set(on: true)
        try await scheduler.rebuild()
        let ids = await center.ids()
        #expect(!ids.contains("umbel.reminder.2027-01-10"))
        #expect(ids.first == "umbel.reminder.2027-01-11")
    }

    @Test func cancelledBeforeItsTimeSuppressesNothing() async throws {
        await source.set(due: days(10, 2))
        try await scheduler.rebuild()
        // At 8:30 the time moves to 18:00: the 9:00 request is cancelled before its time.
        clock.set("2027-01-10T08:30:00Z")
        await source.set(time: "18:00")
        try await scheduler.rebuild()
        #expect(await center.ids().contains("umbel.reminder.2027-01-10"))
        #expect(await source.record.remindedOn == nil)
    }

    @Test func anInterruptedRebuildNeverGivesASecondReminder() async throws {
        await source.set(due: days(10, 2))
        // iOS accepts the requests but the record is left as planned.
        await source.set(fail: true)
        await #expect(throws: (any Error).self) { try await scheduler.rebuild() }
        await source.set(fail: false)
        #expect(await source.record.requests.allSatisfy { !$0.scheduled })
        // Today's fires; reopened, a planned entry that's no longer pending counts as fired.
        clock.set("2027-01-10T12:00:00Z")
        await center.deliver(through: clock.now)
        try await scheduler.rebuild()
        #expect(await source.record.remindedOn == "2027-01-10")
        #expect(await center.ids() == ["umbel.reminder.2027-01-11"])
    }

    @Test func aPlannedEntryStillPendingHasNotFired() async throws {
        await source.set(due: days(11, 1))
        await source.set(fail: true)
        await #expect(throws: (any Error).self) { try await scheduler.rebuild() }
        await source.set(fail: false)
        try await scheduler.rebuild()
        #expect(await source.record.remindedOn == nil)
        #expect(await center.ids() == ["umbel.reminder.2027-01-11"])
    }
}
