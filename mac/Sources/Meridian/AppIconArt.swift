import SwiftUI

// Shared by the app and tools/make_icon.swift, so it imports SwiftUI only.
// The glyphs are drawn shapes, not SF Symbols: Apple's license does not allow symbols in app icons.

/// The icon's look, chosen in Settings › Icon: a light tile with dark art, or the reverse. It doesn't
/// follow the system's light or dark mode.
enum AppIconLook: String, CaseIterable, Identifiable {
    case light, dark

    var id: String { rawValue }
    var isDark: Bool { self == .dark }

    var title: String {
        switch self {
        case .light: String(localized: "Light")
        case .dark: String(localized: "Dark")
        }
    }
}

enum AppIconStyle: String, CaseIterable, Identifiable {
    case columns, roadmap, checkmark, stack, cycle, forward, modules, progress, checklist, focus

    static let standard = AppIconStyle.columns

    var id: String { rawValue }

    var title: String {
        switch self {
        case .columns: String(localized: "Columns")
        case .roadmap: String(localized: "Roadmap")
        case .checkmark: String(localized: "Check")
        case .stack: String(localized: "Stack")
        case .cycle: String(localized: "Cycle")
        case .forward: String(localized: "Forward")
        case .modules: String(localized: "Modules")
        case .progress: String(localized: "Progress")
        case .checklist: String(localized: "Checklist")
        case .focus: String(localized: "Focus")
        }
    }
}

/// A full-bleed icon tile: a flat slate mark with one teal part on a light tile, or the reverse. The
/// same marks and colors as `windows/src/Meridian.Core/AppIconArt.cs`; change both.
struct AppIconTile: View {
    let style: AppIconStyle
    let isDark: Bool
    /// The thin outline that sets a light tile off a light background. The bundle's icon goes without:
    /// macOS 26 boxes an icon with a line along its edge.
    var hasEdge = true

    var body: some View {
        GeometryReader { proxy in
            let side = min(proxy.size.width, proxy.size.height)
            let shape = RoundedRectangle(cornerRadius: side * 0.225, style: .continuous)
            ZStack {
                shape.fill(isDark ? Self.slate : Self.paper)
                if hasEdge { shape.strokeBorder(edge, lineWidth: max(side * 0.008, 0.5)) }
                AppIconGlyph(style: style, color: isDark ? Self.paper : Self.slate, accent: accent)
                    .frame(width: side * 0.58, height: side * 0.58)
            }
            .frame(width: side, height: side)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .aspectRatio(1, contentMode: .fit)
    }

    private static let slate = Color(.sRGB, red: 0x19 / 255, green: 0x28 / 255, blue: 0x37 / 255)
    private static let paper = Color(.sRGB, red: 0xF1 / 255, green: 0xF5 / 255, blue: 0xF8 / 255)

    private var accent: Color {
        isDark
            ? Color(.sRGB, red: 0x45 / 255, green: 0xC2 / 255, blue: 0xB6 / 255)
            : Color(.sRGB, red: 0x00 / 255, green: 0x76 / 255, blue: 0x6E / 255)
    }

    private var edge: Color {
        isDark
            ? Color(.sRGB, red: 0x41 / 255, green: 0x55 / 255, blue: 0x69 / 255)
            : Color(.sRGB, red: 0xCB / 255, green: 0xD6 / 255, blue: 0xDF / 255)
    }
}

/// The mark alone, drawn in a 100 × 100 grid.
struct AppIconGlyph: View {
    let style: AppIconStyle
    let color: Color
    let accent: Color

    var body: some View {
        Canvas { context, size in
            context.scaleBy(x: size.width / 100, y: size.height / 100)
            draw(in: &context)
        }
    }

    private func draw(in context: inout GraphicsContext) {
        let ink = GraphicsContext.Shading.color(color)
        let mark = GraphicsContext.Shading.color(accent)
        func box(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) -> Path {
            Path(roundedRect: CGRect(x: x, y: y, width: w, height: h), cornerRadius: 3)
        }
        func circle(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat) -> Path {
            Path(ellipseIn: CGRect(x: x - r, y: y - r, width: r * 2, height: r * 2))
        }
        func line(_ points: (CGFloat, CGFloat)...) -> Path {
            var path = Path()
            path.addLines(points.map { CGPoint(x: $0.0, y: $0.1) })
            return path
        }
        func stroke(_ path: Path, _ shading: GraphicsContext.Shading, _ width: CGFloat) {
            context.stroke(path, with: shading, style: StrokeStyle(lineWidth: width, lineCap: .round, lineJoin: .round))
        }

        switch style {
        case .columns:
            context.fill(box(10, 14, 22, 72), with: ink)
            context.fill(box(39, 14, 22, 40), with: mark)
            context.fill(box(68, 14, 22, 72), with: ink)
        case .roadmap:
            context.fill(box(8, 16, 46, 18), with: ink)
            context.fill(box(28, 41, 50, 18), with: mark)
            context.fill(box(52, 66, 40, 18), with: ink)
        case .checkmark:
            stroke(box(16, 20, 64, 64), ink, 10)
            stroke(line((34, 48), (49, 63), (88, 18)), mark, 13)
        case .stack:
            context.fill(box(26, 14, 48, 10), with: ink)
            context.fill(box(18, 32, 64, 10), with: ink)
            context.fill(box(10, 50, 80, 36), with: mark)
        case .cycle:
            var arc = Path()
            arc.addArc(center: CGPoint(x: 50, y: 50), radius: 34,
                       startAngle: .degrees(-20), endAngle: .degrees(250), clockwise: false)
            stroke(arc, ink, 12)
            context.fill(circle(50 + 34 * cos(.pi * -55 / 180), 50 + 34 * sin(.pi * -55 / 180), 11), with: mark)
        case .forward:
            stroke(line((20, 20), (48, 50), (20, 80)), ink, 13)
            stroke(line((52, 20), (80, 50), (52, 80)), mark, 13)
        case .modules:
            context.fill(box(12, 12, 34, 34), with: ink)
            context.fill(box(54, 12, 34, 34), with: ink)
            context.fill(box(12, 54, 34, 34), with: ink)
            context.fill(box(54, 54, 34, 34), with: mark)
        case .progress:
            stroke(circle(50, 50, 36), ink, 11)
            var half = Path()
            half.addArc(center: CGPoint(x: 50, y: 50), radius: 22,
                        startAngle: .degrees(90), endAngle: .degrees(270), clockwise: false)
            half.closeSubpath()
            context.fill(half, with: mark)
        case .checklist:
            context.fill(box(10, 14, 16, 16), with: ink)
            context.fill(box(38, 15, 52, 14), with: ink)
            context.fill(box(10, 42, 16, 16), with: ink)
            context.fill(box(38, 43, 40, 14), with: ink)
            context.fill(box(10, 70, 16, 16), with: mark)
            context.fill(box(38, 71, 52, 14), with: mark)
        case .focus:
            stroke(circle(50, 50, 36), ink, 11)
            context.fill(circle(50, 50, 16), with: mark)
        }
    }
}

/// The tile placed on macOS's icon grid: an 824-point tile with a soft shadow on a 1024-point canvas.
struct AppIconCanvas: View {
    let style: AppIconStyle
    let isDark: Bool

    var body: some View {
        GeometryReader { proxy in
            let side = min(proxy.size.width, proxy.size.height)
            AppIconTile(style: style, isDark: isDark)
                .frame(width: side * 824 / 1024, height: side * 824 / 1024)
                .shadow(color: .black.opacity(0.28), radius: side * 0.012, y: side * 0.01)
                .frame(width: side, height: side)
        }
        .aspectRatio(1, contentMode: .fit)
    }
}

/// The icon for the app bundle's .icns: the tile on Apple's 824-in-1024 grid, no shadow or outline. macOS 26
/// shows such an icon as it is; with a shadow outside the tile (as `AppIconCanvas` has, for the Dock icon
/// set at run time) it puts the icon in a gray box.
struct AppIconBundleArt: View {
    let style: AppIconStyle
    let isDark: Bool

    var body: some View {
        GeometryReader { proxy in
            let side = min(proxy.size.width, proxy.size.height)
            AppIconTile(style: style, isDark: isDark, hasEdge: false)
                .frame(width: side * 824 / 1024, height: side * 824 / 1024)
                .frame(width: side, height: side)
        }
        .aspectRatio(1, contentMode: .fit)
    }
}
