import SwiftUI

/// Settings (as chosen in T028): ruled blocks with leaf markers.
struct SettingsView: View {
    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.lg) {
                HemisphereSection()
                ReminderSettingsSection()
                AboutSection()
            }
            .padding(Metrics.md)
        }
        .background(Palette.ground)
        .navigationTitle("Settings")
        .navigationBarTitleDisplayModeInline()
    }
}

/// A ruled block: a 2-pt ink rule, a heading with its leaf marker, then the rows.
struct RuledBlock<Content: View>: View {
    let title: LocalizedStringKey
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: Metrics.sm) {
            Rectangle().fill(Palette.ink).frame(height: 2).accessibilityHidden(true)
            SectionHeading(title: title)
            content
        }
    }
}

private struct AboutSection: View {
    var body: some View {
        RuledBlock(title: "About") {
            LabeledContent("umbel", value: Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")
            Divider().overlay(Palette.rule)
            LabeledContent("Licence", value: "AGPL-3.0, free and open source")
        }
        .foregroundStyle(Palette.ink)
    }
}

extension View {
    /// Inline navigation titles on iPhone and iPad; the Mac has no title display mode.
    func navigationBarTitleDisplayModeInline() -> some View {
        #if os(iOS)
        navigationBarTitleDisplayMode(.inline)
        #else
        self
        #endif
    }
}
