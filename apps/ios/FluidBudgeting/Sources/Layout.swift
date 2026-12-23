import SwiftUI

// The app's layout follows the window, not the device: an iPad in Slide Over or Split View, or a
// narrow Stage Manager window, gets the phone layout, and a big window gets more panes. This is the
// one place that names the breakpoints, the same numbers as web/src/lib/layout.svelte.ts.
// Approved in mockups/adaptive-layout.

/// Sizes in points. Width follows Material 3's window size classes, like the web app.
enum Breakpoints {
    static let medium: CGFloat = 600
    static let expanded: CGFloat = 840
    static let large: CGFloat = 1200
    static let xlarge: CGFloat = 1600

    static let compactHeight: CGFloat = 360
    static let mediumHeight: CGFloat = 480
    static let expandedHeight: CGFloat = 900

    /// A narrow, tall window up to this wide is phone-shaped (about 9:16) and gets the phone layout.
    static let phoneShapeMaxWidth: CGFloat = 840
    static let phoneShapeMaxAspect: CGFloat = 0.6
    /// List and detail sit side by side from this width (outside the phone layout).
    static let twoPanesFrom: CGFloat = 720
}

struct WindowLayout: Equatable {
    enum Width: String { case compact, medium, expanded, large, xlarge }
    enum Height: String { case tiny, compact, medium, expanded }
    enum Arrangement: String { case phone, medium, wide, verywide, short }
    enum Nav: String { case bottom, rail, sidebar }

    var width: Width
    var height: Height
    var arrangement: Arrangement
    var nav: Nav
    var panes: Int

    /// Short and very short windows hide decorations first and keep headers slim.
    var isShort: Bool { arrangement == .short || height == .tiny }

    static func classify(_ size: CGSize) -> WindowLayout {
        let w = max(size.width, 1), h = max(size.height, 1)
        let width: Width = w >= Breakpoints.xlarge ? .xlarge : w >= Breakpoints.large ? .large : w >= Breakpoints.expanded ? .expanded : w >= Breakpoints.medium ? .medium : .compact
        let height: Height = h >= Breakpoints.expandedHeight ? .expanded : h >= Breakpoints.mediumHeight ? .medium : h >= Breakpoints.compactHeight ? .compact : .tiny
        let short = h < Breakpoints.mediumHeight && w > h
        let phoneShaped = w < Breakpoints.medium || (w / h <= Breakpoints.phoneShapeMaxAspect && w < Breakpoints.phoneShapeMaxWidth)
        let arrangement: Arrangement
        if short { arrangement = .short }
        else if phoneShaped { arrangement = .phone }
        else if w < Breakpoints.expanded { arrangement = .medium }
        else if w < Breakpoints.xlarge { arrangement = .wide }
        else { arrangement = .verywide }
        let nav: Nav = arrangement == .phone ? .bottom : (arrangement == .short || arrangement == .medium) ? .rail : .sidebar
        let panes = arrangement == .phone ? 1 : arrangement == .verywide ? 3 : (w >= Breakpoints.twoPanesFrom ? 2 : 1)
        return WindowLayout(width: width, height: height, arrangement: arrangement, nav: nav, panes: panes)
    }

    static let standard = classify(CGSize(width: 390, height: 844))
}

private struct WindowLayoutKey: EnvironmentKey {
    static let defaultValue = WindowLayout.standard
}

extension EnvironmentValues {
    /// The live layout for this window. Screens read it to pick one, two or three panes.
    var windowLayout: WindowLayout {
        get { self[WindowLayoutKey.self] }
        set { self[WindowLayoutKey.self] = newValue }
    }
}

/// Measures the whole window, ignoring the on-screen keyboard (which only takes height from the
/// bottom and never changes the layout), and hands the layout to its content.
struct AdaptiveWindow<Content: View>: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var size = CGSize(width: 390, height: 844)
    @ViewBuilder var content: (WindowLayout) -> Content

    var body: some View {
        let layout = WindowLayout.classify(size)
        content(layout)
            .environment(\.windowLayout, layout)
            .animation(reduceMotion ? nil : .easeOut(duration: 0.22), value: layout)
            .background {
                GeometryReader { geo in
                    Color.clear
                        .onAppear { size = geo.size }
                        .onChange(of: geo.size) { _, new in size = new }
                }
                .ignoresSafeArea()
            }
    }
}
