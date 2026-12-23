import SwiftUI
import UIKit

/// The app icons people can choose. The pictures come from design/icons (scripts/icons.sh).
enum AppIcon: String, CaseIterable, Identifiable {
    case standard = "default", dark, ocean, minimal, mint, sunset, grape, rose
    var id: String { rawValue }
    var title: String { rawValue.capitalized }
    /// The asset catalog name iOS knows it by. nil is the main icon.
    var assetName: String? { self == .standard ? nil : "AppIcon-" + title }

    @MainActor static var current: AppIcon {
        allCases.first { $0.assetName == UIApplication.shared.alternateIconName } ?? .standard
    }
}

/// More > Appearance: choose the app icon.
struct AppearanceSettings: View {
    @State private var current = AppIcon.current
    @State private var failed = false
    @State private var busy = false

    var body: some View {
        Form {
            SwiftUI.Section {
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 76), spacing: 8)], spacing: 14) {
                    ForEach(AppIcon.allCases) { icon in
                        Button { Task { await choose(icon) } } label: {
                            VStack(spacing: 6) {
                                Image("IconPreview-" + icon.rawValue).resizable().frame(width: 60, height: 60)
                                    .clipShape(RoundedRectangle(cornerRadius: 13.5, style: .continuous))
                                    .overlay(RoundedRectangle(cornerRadius: 13.5, style: .continuous).strokeBorder(.primary.opacity(0.12), lineWidth: 0.5))
                                    .padding(4)
                                    .overlay(RoundedRectangle(cornerRadius: 17, style: .continuous).strokeBorder(icon == current ? Color.accentColor : .clear, lineWidth: 2.5))
                                Text(icon.title).font(.footnote).fontWeight(icon == current ? .semibold : .regular).foregroundStyle(.primary)
                            }
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text(icon.title))
                        .accessibilityAddTraits(icon == current ? .isSelected : [])
                    }
                }
                .padding(.vertical, 6)
                .disabled(busy || !UIApplication.shared.supportsAlternateIcons)
            } header: {
                Text("App icon")
            } footer: {
                Text(UIApplication.shared.supportsAlternateIcons
                    ? "Changes the icon on your Home Screen. iOS shows a short message when it's done."
                    : "This device can't change app icons.")
            }
        }
        .navigationTitle("Appearance")
        .alert("The icon couldn't be changed", isPresented: $failed) { Button("OK") {} } message: { Text("Your current icon is still in use. Try again.") }
    }

    private func choose(_ icon: AppIcon) async {
        guard icon != current else { return }
        busy = true
        defer { busy = false }
        do { try await UIApplication.shared.setAlternateIconName(icon.assetName) } catch { failed = true }
        current = AppIcon.current
    }
}
