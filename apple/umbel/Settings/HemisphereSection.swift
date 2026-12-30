import SwiftUI
import UmbelKit

/// Where the plants are (spec FR-021): the hemisphere, never location (US5 adds its tests).
struct HemisphereSection: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        RuledBlock(title: "Where your plants are") {
            Picker("Hemisphere", selection: binding) {
                Text("North").tag(Hemisphere.north)
                Text("South").tag(Hemisphere.south)
            }
            .pickerStyle(.segmented)
            Text("Sets when winter is, for the seasons. umbel never asks for your location.")
                .font(.footnote)
                .foregroundStyle(Palette.inkSecondary)
        }
    }

    private var binding: Binding<Hemisphere> {
        Binding(
            get: { model.settings?.hemisphere ?? .north },
            set: { value in Task { await model.setHemisphere(value) } }
        )
    }
}
