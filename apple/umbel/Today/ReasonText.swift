import Foundation
import UmbelKit

/// Days as the core sends them (`YYYY-MM-DD`) and as people read them: "today",
/// "tomorrow", a weekday within the week, else "12 January".
enum Day {
    static let calendar = Calendar(identifier: .gregorian)

    static func parse(_ text: String) -> Date? {
        let parts = text.split(separator: "-").compactMap { Int($0) }
        guard parts.count == 3 else { return nil }
        var calendar = calendar
        calendar.timeZone = .current
        return calendar.date(from: DateComponents(year: parts[0], month: parts[1], day: parts[2], hour: 12))
    }

    static func string(_ date: Date) -> String {
        var calendar = calendar
        calendar.timeZone = .current
        let c = calendar.dateComponents([.year, .month, .day], from: date)
        return String(format: "%04d-%02d-%02d", c.year ?? 0, c.month ?? 0, c.day ?? 0)
    }

    static func adding(_ days: Int, to text: String) -> String? {
        guard let date = parse(text), let moved = calendar.date(byAdding: .day, value: days, to: date) else { return nil }
        return string(moved)
    }

    static func between(_ from: String, _ to: String) -> Int? {
        guard let a = parse(from), let b = parse(to) else { return nil }
        return calendar.dateComponents([.day], from: a, to: b).day
    }

    /// "today", "tomorrow", "yesterday", "Thursday", or "12 January".
    static func spoken(_ text: String, from today: String) -> String {
        guard let date = parse(text), let offset = between(today, text) else { return text }
        switch offset {
        case 0: return String(localized: "today")
        case 1: return String(localized: "tomorrow")
        case -1: return String(localized: "yesterday")
        case -6 ... 6: return date.formatted(.dateTime.weekday(.wide))
        default: return date.formatted(.dateTime.day().month(.wide))
        }
    }

    /// "Tuesday 29 December".
    static func heading(_ text: String) -> String {
        guard let date = parse(text) else { return text }
        return date.formatted(.dateTime.weekday(.wide).day().month(.wide))
    }
}

/// The plain wording of every `Reason` (contracts/core-api.md "Reason"). Reasons say
/// *check*, never *water* (DESIGN.md "Do").
enum ReasonText {
    static func text(_ reason: Reason, seasonal: Bool = false, today: String) -> String {
        let base = phrase(reason, today: today)
        return seasonal ? String(localized: "\(base), later in winter") : base
    }

    /// A row's reason; care other than watering leads with the task: "Feed: due since
    /// Saturday".
    static func row(_ task: CareTask, _ reason: Reason, today: String) -> String {
        let said = text(reason, today: today)
        guard task != .water else { return said }
        return "\(TaskWords.short(task)): \(said.prefix(1).lowercased())\(said.dropFirst())"
    }

    private static func days(_ n: UInt32) -> String {
        String(localized: "\(Int(n)) days")
    }

    private static func ago(_ n: UInt32) -> String {
        switch n {
        case 0: String(localized: "today")
        case 1: String(localized: "yesterday")
        default: String(localized: "\(Int(n)) days ago")
        }
    }

    private static func phrase(_ reason: Reason, today: String) -> String {
        let on = { (day: String) in Day.spoken(day, from: today) }
        switch reason {
        case .checkSoil(let n):
            return String(localized: "Check soil: watered \(ago(n))")
        case .newPlant:
            return String(localized: "Check soil: a first look at a new plant")
        case .firstGuess(let n):
            return String(localized: "Check soil: first guess, watered \(ago(n))")
        case .checkSooner(let symptom, let soil):
            let noticed = symptomText(symptom)
            if let soil {
                return String(localized: "Check sooner: \(noticed), soil was \(soilText(soil))")
            }
            return String(localized: "Check sooner: \(noticed)")
        case .dueSince(let date):
            return String(localized: "Check soil: due since \(on(date))")
        case .stillDamp(let next):
            return String(localized: "Still damp: next check \(on(next))")
        case .watered(let next):
            return String(localized: "Watered: next check about \(on(next))")
        case .learned(let rhythm, let checks):
            let n = Int(rhythm.rounded())
            return String(localized: "About every \(n) days, learned from \(Int(checks)) checks")
        case .pinned(let n):
            return String(localized: "Every \(days(n)), pinned")
        case .checkRoots:
            return String(localized: "Damp and droopy: check drainage and the roots")
        case .notSure:
            return String(localized: "Not sure: check again tomorrow")
        case .snoozed(let until):
            return String(localized: "Snoozed until \(on(until))")
        case .skipped(let next):
            return String(localized: "Skipped: next check about \(on(next))")
        case .resting:
            return String(localized: "Feeding paused while it rests")
        case .nextUp(let date):
            return String(localized: "All done. Next check \(on(date))")
        }
    }

    static func symptomText(_ symptom: Symptom) -> String {
        switch symptom {
        case .droopy: String(localized: "droopy")
        case .yellowLeaves: String(localized: "yellow leaves")
        case .brownTips: String(localized: "brown tips")
        case .pests: String(localized: "pests")
        }
    }

    /// The answer as the log shows it: "dry enough", "still damp", "not sure".
    static func soilWord(_ soil: Soil) -> String {
        switch soil {
        case .dryEnough: String(localized: "dry enough")
        case .stillDamp: String(localized: "still damp")
        case .notSure: String(localized: "not sure")
        }
    }

    static func soilText(_ soil: Soil) -> String {
        switch soil {
        case .dryEnough: String(localized: "dry enough")
        case .stillDamp: String(localized: "damp")
        case .notSure: String(localized: "hard to tell")
        }
    }

    /// What a toast says after an action: "Fern: snoozed until Thursday".
    static func toast(plant: String, _ message: Reason, today: String) -> String {
        let said = phrase(message, today: today)
        return "\(plant): \(said.prefix(1).lowercased())\(said.dropFirst())"
    }
}
