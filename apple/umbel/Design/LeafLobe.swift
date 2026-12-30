import SwiftUI

/// The one organic shape (DESIGN.md "Shapes"): under the large title, and small as the
/// marker on section headings.
struct LeafLobe: Shape {
    func path(in rect: CGRect) -> Path {
        // Drawn in a 300 × 170 box and scaled to `rect`.
        let sx = rect.width / 300, sy = rect.height / 170
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint {
            CGPoint(x: rect.minX + x * sx, y: rect.minY + y * sy)
        }
        var path = Path()
        path.move(to: p(40, 90))
        path.addCurve(to: p(160, 18), control1: p(20, 40), control2: p(90, 5))
        path.addCurve(to: p(295, 88), control1: p(230, 31), control2: p(300, 28))
        path.addCurve(to: p(155, 158), control1: p(290, 148), control2: p(225, 178))
        path.addCurve(to: p(40, 90), control1: p(85, 138), control2: p(60, 140))
        path.closeSubpath()
        return path
    }
}

/// A section heading with its leaf marker, in Bricolage (DESIGN.md "Hierarchy").
struct SectionHeading: View {
    let title: LocalizedStringKey

    var body: some View {
        HStack(spacing: Metrics.sm) {
            LeafLobe()
                .fill(Palette.leafFill)
                .frame(width: 16, height: 12)
                .accessibilityHidden(true)
            Text(title)
                .displayFont(.heading)
                .foregroundStyle(Palette.ink)
        }
        .accessibilityAddTraits(.isHeader)
    }
}
