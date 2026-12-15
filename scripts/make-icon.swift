// Placeholder app icon for Fini: a white tick on Fini Blue in a macOS-style rounded square.
// Run: swift scripts/make-icon.swift && iconutil -c icns build/Fini.iconset -o resources/Fini.icns
import AppKit

let out = "build/Fini.iconset"
try? FileManager.default.createDirectory(atPath: out, withIntermediateDirectories: true)
let sizes: [(String, CGFloat)] = [
    ("icon_16x16", 16), ("icon_16x16@2x", 32), ("icon_32x32", 32), ("icon_32x32@2x", 64),
    ("icon_128x128", 128), ("icon_128x128@2x", 256), ("icon_256x256", 256), ("icon_256x256@2x", 512),
    ("icon_512x512", 512), ("icon_512x512@2x", 1024),
]
for (name, px) in sizes {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(px), pixelsHigh: Int(px), bitsPerSample: 8,
                               samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
                               bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    let s = px / 1024
    // Apple's icon grid: 824 pt body inset 100 pt, corner radius ~185 pt.
    let body = NSRect(x: 100 * s, y: 100 * s, width: 824 * s, height: 824 * s)
    let path = NSBezierPath(roundedRect: body, xRadius: 185 * s, yRadius: 185 * s)
    NSGradient(starting: NSColor(srgbRed: 0.30, green: 0.50, blue: 0.95, alpha: 1),
               ending: NSColor(srgbRed: 0.12, green: 0.37, blue: 0.84, alpha: 1))!.draw(in: path, angle: -90)
    let tick = NSBezierPath()
    tick.move(to: NSPoint(x: 312 * s, y: 520 * s))
    tick.line(to: NSPoint(x: 450 * s, y: 385 * s))
    tick.line(to: NSPoint(x: 712 * s, y: 650 * s))
    tick.lineWidth = 92 * s
    tick.lineCapStyle = .round
    tick.lineJoinStyle = .round
    NSColor.white.setStroke()
    tick.stroke()
    NSGraphicsContext.restoreGraphicsState()
    try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: "\(out)/\(name).png"))
}
