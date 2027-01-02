import SwiftUI
import UmbelKit

struct RootView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Group {
            switch model.state {
            case .opening:
                ProgressView()
                    .accessibilityLabel("Opening your plants")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            case .firstRun:
                FirstRunView()
            case .hemisphereOnly:
                HemisphereStep(confirm: { hemisphere in
                    await model.chooseHemisphere(hemisphere)
                    return nil
                })
            case .ready:
                MainTabs()
            case .failed(let error):
                LibraryErrorView(error: error)
            }
        }
        .background(Palette.ground)
        .tint(Palette.leafStroke)
    }
}

struct MainTabs: View {
    var body: some View {
        TabView {
            Tab("Today", systemImage: "checkmark.circle") {
                NavigationStack { TodayView() }
            }
            Tab("Plants", systemImage: "leaf") {
                NavigationStack { PlantListView() }
            }
        }
    }
}
