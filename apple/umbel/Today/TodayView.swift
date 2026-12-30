import SwiftUI

/// Today (US2 builds the list in T051). Until there are plants: a short welcome and one way
/// to add a plant (spec edge case "No plants yet").
struct TodayView: View {
    var body: some View {
        ScrollView {
            VStack(spacing: Metrics.md) {
                LeafLobe()
                    .fill(Palette.leafFill)
                    .frame(width: 64, height: 40)
                    .accessibilityHidden(true)
                Text("Add your first plant")
                    .displayFont(.spec)
                    .foregroundStyle(Palette.ink)
                Text("Give it a name; a photo, a room and its kind are optional. umbel takes a first look today and learns its rhythm from there.")
                    .multilineTextAlignment(.center)
                    .foregroundStyle(Palette.inkSecondary)
            }
            .padding(.horizontal, Metrics.lg)
            .padding(.top, 70)
        }
        .background(Palette.ground)
        .navigationTitle("Today")
    }
}
