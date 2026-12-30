import SwiftUI
import UmbelKit

/// When the library doesn't open. Never offers to start over: umbel never creates a new
/// library over one that exists (spec edge case "The encrypted store can't be opened").
struct LibraryErrorView: View {
    @Environment(AppModel.self) private var model
    let error: UmbelKitError

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.md) {
                Image(systemName: symbol)
                    .font(.system(size: 44, weight: .light))
                    .foregroundStyle(Palette.ink)
                    .accessibilityHidden(true)
                    .padding(.top, 40)
                Text(title)
                    .displayFont(.plantName)
                    .foregroundStyle(Palette.ink)
                    .accessibilityAddTraits(.isHeader)
                Text(message).foregroundStyle(Palette.inkSecondary)
                if !advice.isEmpty {
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(advice, id: \.self) { line in
                            Label(line, systemImage: "circle.fill")
                                .labelStyle(BulletLabel())
                        }
                    }
                }
                if isRepair {
                    Button("Repair and open") { Task { await model.repair() } }
                        .buttonStyle(PrimaryButtonStyle())
                        .padding(.top, Metrics.sm)
                }
                Button("Try again") { Task { await model.start() } }
                    .buttonStyle(SecondaryButtonStyle())
                Text(footnote)
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
            }
            .padding(Metrics.lg)
        }
        .background(Palette.ground)
    }

    private var isRepair: Bool { error == .library(.NeedsRepair) }

    private var symbol: String {
        switch error {
        case .deviceLocked: "lock"
        case .library(.NeedsRepair): "exclamationmark.triangle"
        default: "lock.trianglebadge.exclamationmark"
        }
    }

    private var title: String {
        switch error {
        case .deviceLocked: "Unlock your iPhone to see your plants"
        case .library(.NeedsRepair): "umbel stopped in the middle of saving"
        case .library(.StorageFull): "Your iPhone's storage is full"
        case .library(.Busy): "Your plants are open somewhere else"
        case .library(.UnsupportedVersion): "This library is from a newer umbel"
        default: "umbel can't open your plants"
        }
    }

    private var message: String {
        switch error {
        case .deviceLocked:
            "Your plants are encrypted with a key that's available once this iPhone has been unlocked."
        case .library(.NeedsRepair):
            "Your plants are still there. umbel can finish repairing the last change, which takes a moment."
        case .library(.StorageFull):
            "umbel needs a little space to open your plants. Free some space and try again."
        case .library(.Busy):
            "Another copy of umbel is using your library. Close it and try again."
        case .library(.UnsupportedVersion):
            "Update umbel from the App Store to open it. Nothing was changed."
        default:
            "The library on this iPhone doesn't open with its key, or it's damaged. umbel won't replace it with an empty one."
        }
    }

    private var advice: [String] {
        switch error {
        case .library(.WrongKeyOrDamaged), .library(.Damaged), .keyMissing, .keychain, .library(.NotEncrypted):
            ["Restart your iPhone and open umbel again.",
             "Keep umbel installed: deleting it removes the key.",
             "Backups and restore arrive in umbel 1.0."]
        default: []
        }
    }

    private var footnote: String {
        isRepair
            ? "Nothing is deleted or replaced. Repairing needs this iPhone's key for your plants, which it has."
            : "Your library is kept exactly as it is."
    }
}

private struct BulletLabel: LabelStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            configuration.icon.font(.system(size: 5)).foregroundStyle(Palette.ink).accessibilityHidden(true)
            configuration.title.foregroundStyle(Palette.ink)
        }
    }
}
