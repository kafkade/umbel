import SwiftUI

@main
struct UmbelApp: App {
    init() {
        Typography.registerFonts()
    }

    var body: some Scene {
        WindowGroup {
            Color.clear
                .accessibilityIdentifier("umbel.root")
        }
    }
}
