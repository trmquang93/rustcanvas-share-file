#if canImport(UIKit)
import Foundation
import RustCanvasPluginKit
import UIKit

/// Swift half of the `files` plugin: `share {path, mime, name}` shows the system share sheet for a file Rust wrote
/// under the app's data folder. Replies `{}` once the sheet is up; fails when there is no file or nowhere to present.
public final class FilesPlugin: RustCanvasPlugin {
    public let ns = "files"
    private var ctx: RustCanvasContext?

    public init() {}

    public func start(_ ctx: RustCanvasContext) { self.ctx = ctx }

    public func call(_ call: RustCanvasCall) {
        guard call.op == "share" else {
            ctx?.fail(call.token, "unknown op '\(call.op)'")
            return
        }
        let token = call.token
        let path = call.args["path"] as? String ?? ""
        let name = call.args["name"] as? String ?? ""
        Task { @MainActor in
            do {
                let url = try Self.shareable(path: path, name: name)
                let sheet = UIActivityViewController(activityItems: [url], applicationActivities: nil)
                let top = try Self.topViewController()
                sheet.popoverPresentationController?.sourceView = top.view  // iPad
                sheet.popoverPresentationController?.sourceRect = CGRect(x: top.view.bounds.midX, y: top.view.bounds.maxY - 80, width: 1, height: 1)
                top.present(sheet, animated: true) { self.ctx?.reply(token, [:]) }
            } catch {
                ctx?.fail(token, error.localizedDescription)
            }
        }
    }

    /// The file, copied to a temporary folder under its display name so the receiving app sees that name.
    static func shareable(path: String, name: String) throws -> URL {
        let fm = FileManager.default
        let src = URL(fileURLWithPath: path)
        guard fm.fileExists(atPath: src.path) else { throw ShareError("no file to share") }
        let clean = name.replacingOccurrences(of: "/", with: "-").trimmingCharacters(in: .whitespaces)
        guard !["", ".", "..", src.lastPathComponent].contains(clean) else { return src }
        let dir = fm.temporaryDirectory.appendingPathComponent("share", isDirectory: true)
        try fm.createDirectory(at: dir, withIntermediateDirectories: true)
        let dst = dir.appendingPathComponent(clean)
        try? fm.removeItem(at: dst)
        try fm.copyItem(at: src, to: dst)
        return dst
    }

    /// The view controller on top of the key window.
    @MainActor
    private static func topViewController() throws -> UIViewController {
        guard let scene = UIApplication.shared.connectedScenes.compactMap({ $0 as? UIWindowScene }).first,
              let root = scene.windows.first(where: \.isKeyWindow)?.rootViewController ?? scene.windows.first?.rootViewController else {
            throw ShareError("no window to present from")
        }
        var top = root
        while let next = top.presentedViewController { top = next }
        return top
    }
}

private struct ShareError: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}
#endif
