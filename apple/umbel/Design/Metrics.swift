import SwiftUI

/// Spacing and corners (DESIGN.md "spacing", "rounded").
enum Metrics {
    static let xs: CGFloat = 4
    static let sm: CGFloat = 8
    static let md: CGFloat = 16
    static let lg: CGFloat = 26
    static let xl: CGFloat = 32

    static let hairlineCorner: CGFloat = 2
    static let buttonCorner: CGFloat = 4
    static let choiceCorner: CGFloat = 12

    /// Rows are at least this tall, with a photo of `rowPhoto` points.
    static let rowMinHeight: CGFloat = 68
    static let rowPhoto: CGFloat = 48
    static let buttonHeight: CGFloat = 48
    static let choiceHeight: CGFloat = 52
}
