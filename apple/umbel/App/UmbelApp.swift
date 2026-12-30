import KafkadeProtection
import SwiftUI

@main
struct UmbelApp: App {
    @State private var model = AppModel()

    init() {
        Typography.registerFonts()
    }

    var body: some Scene {
        WindowGroup {
            RootView()
                .environment(model)
                .task { await model.start() }
                .coverWhenInactive { Palette.ground.ignoresSafeArea() }
                .preferredColorScheme(Self.forcedScheme)
        }
    }

    /// UI tests choose the appearance with `-umbel-appearance dark` (debug builds only): the
    /// simulator doesn't apply `XCUIDevice.appearance` to the app.
    private static var forcedScheme: ColorScheme? {
        #if DEBUG
        switch UserDefaults.standard.string(forKey: "umbel-appearance") {
        case "dark": .dark
        case "light": .light
        default: nil
        }
        #else
        nil
        #endif
    }
}
