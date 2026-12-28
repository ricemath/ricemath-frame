// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFrame",
    products: [
        .library(name: "RiceMathFrame", targets: ["RiceMathFrame"]),
        .executable(name: "RiceMathFrameExample", targets: ["RiceMathFrameExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFrame", path: "Sources/CRiceMathFrame"),
        .target(name: "RiceMathFrame", dependencies: ["CRiceMathFrame"]),
        .executableTarget(name: "RiceMathFrameExample", dependencies: ["RiceMathFrame"]),
        .testTarget(
            name: "RiceMathFrameTests",
            dependencies: ["RiceMathFrame"],
            path: "tests/RiceMathFrameTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
