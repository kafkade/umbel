#if DEBUG
import Foundation
import UmbelKit

/// Loads a test fixture named on the command line, for UI tests and development only
/// (tasks T026). Never compiled into a release build (apple/project.yml).
///
/// Launch arguments: `-umbel-fixture today-mixed` (or `twenty-plants`,
/// `two-hundred-plants`), and optionally `-umbel-today 2027-01-01`.
enum FixtureLoader {
    static var requested: String? {
        UserDefaults.standard.string(forKey: "umbel-fixture")
    }

    static func loadIfRequested(into kit: UmbelKit) async {
        guard let name = requested else { return }
        let today = UserDefaults.standard.string(forKey: "umbel-today") ?? todayString()
        try? await kit.loadFixture(name, today: today)
    }

    private static func todayString() -> String {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter.string(from: Date())
    }
}
#endif
