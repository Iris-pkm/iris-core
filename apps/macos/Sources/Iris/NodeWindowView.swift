import AppKit
import SwiftUI
import IrisCore

/// The content of a secondary "Open in New Window" node window
/// (`ARCHITECTURE.md` §9 Multi-window, `IrisApp`'s `"Note"` `WindowGroup`).
/// Same shell as `AppShell`'s own non-project node route (`NodeEditorView` +
/// `RightRail`) — a node doesn't get a different layout just for being in
/// its own window.
///
/// `session.engine` can be `nil` here in one real case: macOS restoring a
/// previously-open node window on relaunch, before `OnboardingView` has
/// reopened a vault. Shown as an explicit "vault not open" state rather than
/// crashing on a force-unwrap or silently showing nothing.
struct NodeWindowView: View {
    @ObservedObject var session: VaultSession
    let relPath: String?

    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.openWindow) private var openWindow
    private var c: Palette.Colors { Palette.colors(for: colorScheme) }

    var body: some View {
        Group {
            if let engine = session.engine, let relPath {
                HStack(spacing: 0) {
                    NodeEditorView(engine: engine, relPath: relPath, onOpenNode: { openNodeWindow($0.path, using: openWindow) })
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                    Divider().background(c.borderDefault)
                    RightRail(engine: engine, relPath: relPath)
                }
            } else {
                VStack(spacing: Space.sm) {
                    Text("No vault open").font(Typography.h1()).foregroundStyle(c.textPrimary)
                    Text("Open Iris's main window and open a vault first.")
                        .font(Typography.bodySans())
                        .foregroundStyle(c.textSecondary)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .background(c.bgCanvas)
        .background(NodeWindowFullscreen(path: relPath))
        .environmentObject(session)
        .frame(minWidth: 480, idealWidth: 720, minHeight: 400, idealHeight: 600)
    }
}

/// Capture the source before SwiftUI makes the target the key window.
@MainActor
func openNodeWindow(_ path: String, using openWindow: OpenWindowAction) {
    NodeWindowRequests.shared.request(path, sourceIsFullScreen: NSApp.keyWindow?.styleMask.contains(.fullScreen) == true)
    openWindow(value: path)
}

@MainActor
final class NodeWindowRequests: ObservableObject {
    static let shared = NodeWindowRequests()
    @Published private var pending: Set<String> = []

    func request(_ path: String, sourceIsFullScreen: Bool) {
        if sourceIsFullScreen { pending.insert(path) }
        else { pending.remove(path) }
    }

    func consume(_ path: String) -> Bool {
        guard pending.contains(path) else { return false }
        pending.remove(path)
        return true
    }
}

private struct NodeWindowFullscreen: NSViewRepresentable {
    let path: String?
    @ObservedObject private var requests = NodeWindowRequests.shared

    func makeNSView(context: Context) -> WindowView { WindowView() }

    func updateNSView(_ view: WindowView, context: Context) {
        view.path = path
        view.applyRequest()
    }

    final class WindowView: NSView {
        var path: String?

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            applyRequest()
        }

        func applyRequest() {
            guard let window, let path else { return }
            // Defer published-state updates and AppKit's transition until layout finishes.
            DispatchQueue.main.async { [weak window] in
                guard let window, NodeWindowRequests.shared.consume(path),
                      !window.styleMask.contains(.fullScreen) else { return }
                window.toggleFullScreen(nil)
            }
        }
    }
}
