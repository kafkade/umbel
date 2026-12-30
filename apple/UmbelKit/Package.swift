// swift-tools-version: 6.2
import PackageDescription

// UmbelKit: the bindings to umbel's Rust code behind one actor, and the only Swift that talks
// to Rust (ADR 0001). UmbelFFI.xcframework and Sources/UmbelKit/Generated come from
// scripts/build-umbelkit.sh and aren't committed.
let package = Package(
    name: "UmbelKit",
    platforms: [.iOS(.v26), .macOS(.v26)],
    products: [.library(name: "UmbelKit", targets: ["UmbelKit"])],
    dependencies: [
        .package(url: "https://github.com/kafkade/kafkade-core", exact: "0.2.2"),
    ],
    targets: [
        .binaryTarget(name: "UmbelFFI", path: "UmbelFFI.xcframework"),
        .target(
            name: "UmbelKit",
            dependencies: [
                "UmbelFFI",
                .product(name: "KafkadeKeychain", package: "kafkade-core"),
                .product(name: "KafkadeProtection", package: "kafkade-core"),
            ]
        ),
        .testTarget(
            name: "UmbelKitTests",
            dependencies: [
                "UmbelKit",
                .product(name: "KafkadeTestSupport", package: "kafkade-core"),
            ]
        ),
    ],
    swiftLanguageModes: [.v6]
)
