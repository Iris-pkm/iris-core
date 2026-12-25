import SwiftUI

/// Visible navigation help over the existing capture and node workflows (T22).
struct GettingStartedView: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme
    private var c: Palette.Colors { Palette.colors(for: colorScheme) }

    var body: some View {
        VStack(alignment: .leading, spacing: Space.lg) {
            HStack {
                Text("Find your way around Iris").font(Typography.h1())
                Spacer()
                Button("Done") { dismiss() }.keyboardShortcut(.cancelAction)
            }
            ScrollView {
                VStack(alignment: .leading, spacing: Space.lg) {
                    entry("Capture a task", "Click Capture above the sidebar, or press ⌘⇧C even outside Iris. Capture currently creates tasks; save one to see it in Today.")
                    entry("Open the Node Editor", "Click a note or task in a list, or find it with Search (⌘K). Projects open their dashboard; click Edit project note to edit the body or tags.")
                    entry("Inspect Dev Mode", "Open a node, then click Dev Mode · YAML in its right panel to inspect the raw frontmatter.")
                    entry("Project Tasks", "Open a project from the sidebar, then click Project Tasks in its header. Back returns to the project.")
                    entry("Timeline, Graph and Plugins", "Timeline and Plugins are in the scrolling sidebar. Open graph is pinned at the bottom; open a node first to enable it, or press ⌘G. Graph and Timeline have their own Back controls.")
                    entry("Search", "Click Search vault or press ⌘K. A result's title is above its file path. Use ↑↓ and Return to open a result; Escape or a click outside closes search.")
                }
            }
        }
        .font(Typography.bodySans())
        .foregroundStyle(c.textPrimary)
        .padding(Space.xl)
        .frame(width: 640, height: 540)
        .background(c.bgSurface)
    }

    private func entry(_ title: String, _ detail: String) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            Text(title).font(Typography.bodySans()).fontWeight(.semibold)
            Text(detail).foregroundStyle(c.textSecondary)
        }
    }
}
