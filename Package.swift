// swift-tools-version: 6.0
import PackageDescription
import Foundation
let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().path
let rustLibrary = ProcessInfo.processInfo.environment["NEPTYPE_RUST_LIBRARY"] ?? root + "/engine/target/release/libneptype_engine.a"

let package = Package(
    name: "NepType",
    platforms: [.macOS(.v13), .iOS(.v17)],
    products: [.library(name: "NepaliCore", targets: ["NepaliCore"])],
    targets: [
        .systemLibrary(name: "CNepTypeEngine", path: "shared/include"),
        .target(name: "NepaliCore", dependencies: ["CNepTypeEngine"], linkerSettings: [.unsafeFlags([rustLibrary])]),
        .testTarget(name: "NepaliCoreTests", dependencies: ["NepaliCore"])
    ]
)

// The Mac apps. Linux builds and tests only NepaliCore.
#if os(macOS)
package.products += [.executable(name: "NepType", targets: ["NepaliKeyboard"]), .executable(name: "NepTypeInput", targets: ["NepTypeInput"])]
package.dependencies += [.package(url: "https://github.com/sparkle-project/Sparkle", from: "2.6.4")]
package.targets += [
    // Sparkle.framework is embedded in NepType.app/Contents/Frameworks by scripts/build.sh.
    .executableTarget(name: "NepaliKeyboard", dependencies: ["NepaliCore", .product(name: "Sparkle", package: "Sparkle", condition: .when(platforms: [.macOS]))], linkerSettings: [.unsafeFlags(["-Xlinker", "-rpath", "-Xlinker", "@executable_path/../Frameworks"])]),
    .executableTarget(name: "NepTypeInput", dependencies: ["NepaliCore"])
]
#endif
