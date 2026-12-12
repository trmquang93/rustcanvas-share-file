// swift-tools-version:5.9
import PackageDescription

// Swift half of rustcanvas-share-file. SwiftPM needs this file at the repo root; the sources live in ios/.
// An app with its own copy of RustCanvasPluginKit overrides the dependency with it.
let package = Package(
    name: "RustCanvasShareFile",
    platforms: [.iOS(.v15), .macOS(.v13)],
    products: [.library(name: "RustCanvasShareFile", targets: ["RustCanvasShareFile"])],
    dependencies: [.package(url: "https://github.com/trmquang93/RustCanvasPluginKit.git", from: "0.1.0")],
    targets: [
        .target(
            name: "RustCanvasShareFile",
            dependencies: [.product(name: "RustCanvasPluginKit", package: "RustCanvasPluginKit")],
            path: "ios/Sources/RustCanvasShareFile"
        )
    ]
)
