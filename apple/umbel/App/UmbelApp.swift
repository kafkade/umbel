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
        }
    }
}
