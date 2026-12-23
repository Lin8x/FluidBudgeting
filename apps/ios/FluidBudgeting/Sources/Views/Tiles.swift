import SwiftUI

/// One color per section, the same on every platform (web: src/lib/tiles.ts).
enum TileColor {
    case blue, green, teal, orange, red, purple, pink, indigo, gray, graphite

    var gradient: LinearGradient {
        let (top, bottom): (UInt32, UInt32) = switch self {
        case .blue: (0x4DA6FB, 0x0A62E0)
        case .green: (0x46C871, 0x12883F)
        case .teal: (0x2FC4B4, 0x067C78)
        case .orange: (0xFBA63C, 0xDD6508)
        case .red: (0xFB7767, 0xD62B2B)
        case .purple: (0xA285FB, 0x6A3FE0)
        case .pink: (0xFB82B1, 0xD62F72)
        case .indigo: (0x7D8CF8, 0x3D46D4)
        case .gray: (0x98A1AF, 0x636C7A)
        case .graphite: (0x6D7787, 0x2B313C)
        }
        func color(_ v: UInt32) -> Color { Color(red: Double(v >> 16 & 255) / 255, green: Double(v >> 8 & 255) / 255, blue: Double(v & 255) / 255) }
        return LinearGradient(colors: [color(top), color(bottom)], startPoint: .top, endPoint: .bottom)
    }
}

/// A list row label with a white symbol on a small colored tile, like System Settings.
struct TileLabel: View {
    let title: String
    let symbol: String
    let color: TileColor
    init(_ title: String, symbol: String, color: TileColor) { self.title = title; self.symbol = symbol; self.color = color }

    var body: some View {
        Label { Text(title) } icon: {
            Image(systemName: symbol)
                .font(.system(size: 14, weight: .semibold))
                .foregroundStyle(.white)
                .shadow(color: .black.opacity(0.25), radius: 0.5, y: 0.5)
                .frame(width: 29, height: 29)
                .background(color.gradient, in: RoundedRectangle(cornerRadius: 7, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 7, style: .continuous).strokeBorder(LinearGradient(colors: [.white.opacity(0.5), .clear], startPoint: .top, endPoint: .center), lineWidth: 0.7))
        }
    }
}

/// An empty screen with a picture in the app icon's style.
struct EmptyState: View {
    let title: String
    let picture: String
    let text: String
    init(_ title: String, picture: String, text: String) { self.title = title; self.picture = picture; self.text = text }

    var body: some View {
        ContentUnavailableView {
            Label { Text(title) } icon: { Image("Empty-" + picture).resizable().scaledToFit().frame(width: 120, height: 120) }
        } description: { Text(text) }
    }
}

/// Choose a built-in picture for the profile.
struct AvatarPicker: View {
    @EnvironmentObject var store: Store
    static let all = ["bear", "cat", "bunny", "frog", "panda", "mouse"]

    var body: some View {
        let chosen = store.settings["avatar"].string
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 60))], spacing: 10) {
            ForEach([""] + Self.all, id: \.self) { a in
                Button { store.setSetting("avatar", a) } label: {
                    Group {
                        if a.isEmpty { Image(systemName: "person.fill").font(.title2).foregroundStyle(.white).frame(width: 48, height: 48).background(TileColor.blue.gradient, in: Circle()) }
                        else { Image("Avatar-" + a).resizable().frame(width: 48, height: 48).clipShape(Circle()) }
                    }
                    .padding(3)
                    .overlay(Circle().strokeBorder(chosen == a ? Color.accentColor : .clear, lineWidth: 2.5))
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(a.isEmpty ? "No picture" : a.capitalized))
                .accessibilityAddTraits(chosen == a ? .isSelected : [])
            }
        }
        .padding(.vertical, 4)
    }
}
